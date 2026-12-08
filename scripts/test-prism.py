"""Read-only original corpus; formatting writes are restricted to temporary copies."""
from pathlib import Path
import concurrent.futures, hashlib, json, shutil, subprocess, tempfile, time
root=Path(__file__).resolve().parents[1]
source=Path('/home/snowdeen/Dev/projects/prism')
exe=str(root/'target/debug/rustfmt-next')
work=Path(tempfile.mkdtemp(prefix='prism-format-battery-'))
base=work/'baseline'
shutil.copytree(source,base,ignore=shutil.ignore_patterns('target','.git'),symlinks=True)
(base/'.git').mkdir()
files=sorted(p.relative_to(base) for p in base.rglob('*.rs') if not p.is_symlink())
def digest(folder):
 return {str(p):hashlib.sha256((folder/p).read_bytes()).hexdigest() for p in files}
original=digest(source)
config=work/'empty.toml';config.write_text('')
def run(args,cwd=base,input=None):
 start=time.monotonic()
 try:
  r=subprocess.run(args,cwd=cwd,input=input,capture_output=True,text=True,timeout=90)
  return dict(command=args,code=r.returncode,seconds=round(time.monotonic()-start,3),stderr=r.stderr,stdout=r.stdout)
 except subprocess.TimeoutExpired:return dict(command=args,code='timeout',seconds=90,stderr='timeout',stdout='')
results=[]
for preset in ['default','systems','gpuopen','compact','preserve']:
 for backend in [True,False]:
  folder=work/f'{preset}-{backend}'
  shutil.copytree(base,folder,symlinks=True)
  flags=['--preset',preset,'--config-path',str(config),'--backend-rustfmt',str(backend).lower(),'--threads','4']
  before=digest(folder)
  for mode in ['--check','--diff','write']:
   args=[exe,'--all',*flags]+([] if mode=='write' else [mode])
   r=run(args,folder);r.update(preset=preset,backend=backend,mode=mode)
   r['stdout_bytes']=len(r.pop('stdout').encode());results.append(r)
  changed=digest(folder)!=before
  results[-1]['files_changed']=changed
  if results[-1]['code']==0:
   r=run([exe,'--all','--check',*flags],folder);r.update(preset=preset,backend=backend,mode='check-after-write');r.pop('stdout');results.append(r)
  elif changed:raise RuntimeError('Failed batch modified files')
def file_test(task):
 path,backend=task
 flags=['--preset','gpuopen','--config-path',str(config),'--backend-rustfmt',str(backend).lower()]
 r=run([exe,'--stdout',str(path),*flags]);out=r.pop('stdout');r.update(file=str(path),backend=backend)
 if r['code']==0:
  second=run([exe,'--stdin',*flags],input=out)
  r['stable']=second['code']==0 and second['stdout']==out
  if not r['stable']:r['second_error']=second['stderr']
 return r
with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
 per_file=list(pool.map(file_test,[(p,b) for p in files for b in [True,False]]))
assert original==digest(source),'Original Prism changed'
report=dict(source=str(source),temporary_copy=str(work),files=len(files),original_unchanged=True,commands=results,per_file=per_file)
(root/'reports/prism-battery.json').write_text(json.dumps(report,indent=2))
lines=['# Prism CLI battery','',f'{len(files)} Rust files; original source unchanged.',f'Temporary copies: `{work}`','', '| Preset | Backend | Mode | Exit |','| --- | --- | --- | --- |']
for r in results:lines.append(f"| {r['preset']} | {r['backend']} | {r['mode']} | {r['code']} |")
for backend in [True,False]:
 good=[r for r in per_file if r['backend']==backend and r['code']==0 and r.get('stable')]
 bad=[r for r in per_file if r['backend']==backend and (r['code']!=0 or not r.get('stable'))]
 lines+=['',f'## gpuopen, backend={backend}',f'{len(good)} files passed with identical second output; {len(bad)} failed.']
 for r in bad:lines += ['',f"### {r['file']}",'```text',r['stderr'].strip() or r.get('second_error','non-idempotent output'),'```']
(root/'reports/prism-battery.md').write_text('\n'.join(lines)+'\n')
print(json.dumps(dict(files=len(files),original_unchanged=True,results=[dict(backend=b,passed=sum(r['code']==0 and r.get('stable',False) for r in per_file if r['backend']==b),failed=sum(r['code']!=0 or not r.get('stable',False) for r in per_file if r['backend']==b)) for b in [True,False]])))
