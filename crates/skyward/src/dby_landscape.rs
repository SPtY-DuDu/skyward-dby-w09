// DBY-W09: landscape with USB on the right. Logical (x,y) maps to (H-1-y,x).
pub fn rotate(src: &[u8], dst: &mut [u8], w: usize, h: usize) {
    assert_eq!(src.len(), w*h*4);
    assert_eq!(src.len(), dst.len());
    let src = src.as_chunks::<4>().0;
    let dst = dst.as_chunks_mut::<4>().0;
    // Keep the transposed rows in cache, including partial edge tiles.
    for y0 in (0..h).step_by(32) {
        for x0 in (0..w).step_by(32) {
            for x in x0..(x0+32).min(w) {
                let row = &mut dst[x*h..(x+1)*h];
                for y in y0..(y0+32).min(h) {
                    row[h-1-y] = src[y*w+x];
                }
            }
        }
    }
}
pub fn touch(u: f32, v: f32, w: f32, h: f32) -> (f32,f32) {
    (v.clamp(0.,1.)*(w-1.), (1.-u.clamp(0.,1.))*(h-1.))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        for (w,h) in [(67,39),(2560,1600)] {
            let src:Vec<_>=(0..w*h).flat_map(|i:usize| (i as u32).to_le_bytes()).collect();
            let mut dst=vec![0;src.len()];
            rotate(&src,&mut dst,w,h);
            for i in 0..w*h {
                let (x,y)=touch((i%h) as f32/(h-1) as f32,(i/h) as f32/(w-1) as f32,w as f32,h as f32);
                let j=(y.round() as usize*w+x.round() as usize)*4;
                assert_eq!(dst[4*i..4*i+4],src[j..j+4]);
            }
        }
    }
}
