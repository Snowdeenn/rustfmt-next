use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use formatter_config::Config;
use formatter_core::format;
use std::hint::black_box;
fn benches(c: &mut Criterion)
{
    let mut group = c.benchmark_group("formatting");
    group.sample_size(10);
    for statements in [100, 1000]
    {
        let mut source = String::from("fn f() {\n");
        for n in 0..statements
        {
            source.push_str(&format!(
                "    let x_{n} = {n};\n    let longer_{n} = {n};\n\n"
            ));
        }
        source.push_str("}\n");
        let mut config = Config::preset("systems").unwrap();
        config.backend.rustfmt = false;
        group.throughput(Throughput::Bytes(source.len() as u64));
        group.bench_with_input(BenchmarkId::new("systems", statements), &source, |b, s|
            {
                b.iter(|| format(black_box(s), black_box(&config)).unwrap())
            });
    }
    group.finish();
}
criterion_group!(formatting, benches);
criterion_main!(formatting);
