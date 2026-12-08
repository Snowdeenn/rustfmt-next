pub const MASK: u64 = 0xDEAD_BEEFu64;
#[repr(C)]
pub struct Image
{
    pub width:  u32,
    pub height: u32,
    pub pitch:  u64
}
impl Image
{
    pub fn size(
        &self
    ) -> u64
    {
        let row   = self.width as u64;
        let slice = row * self.height as u64;
        if  row           > 0
            && self.pitch > 0
        {
            slice + self.pitch
        }
        else
        {
            0
        }
    }
}
