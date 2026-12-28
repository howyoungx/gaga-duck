//! Does a picture tell the truth about where it is another one than the last?
use gaga_core::canvas::Px;
use gaga_core::pet::Frame;

/// The last picture: its size, and both of its sheets.
#[derive(Default)]
pub struct Seen(Option<([usize; 2], [Vec<Px>; 2])>);

impl Seen {
    /// Shows it the next one. Gives how many pixels of each sheet may have changed.
    pub fn next(&mut self, f: &Frame, what: &str) -> [usize; 2] {
        let [w, h] = [f.body.w, f.body.h];
        let sheets = [f.body, f.air];
        for (k, [l, t, r, b]) in f.parts.into_iter().enumerate() {
            assert!(l <= r && t <= b && r <= w && b <= h, "{what}, sheet {k}: {:?} is not a part of {w} x {h}", f.parts[k]);
            let Some((_, was)) = self.0.as_ref().filter(|s| s.0 == [w, h]) else { continue };
            for (y, (old, new)) in was[k].chunks_exact(w).zip(sheets[k].px.chunks_exact(w)).enumerate().filter(|(_, (a, b))| a != b) {
                for x in (0..w).filter(|&x| old[x] != new[x]) {
                    assert!((l..r).contains(&x) && (t..b).contains(&y), "{what}, sheet {k}: {x},{y} has changed, and not only {:?}", f.parts[k]);
                }
            }
        }
        assert_eq!(f.same, f.parts == [[0; 4]; 2], "{what}");
        self.0 = Some(([w, h], sheets.map(|c| c.px.to_vec())));
        f.parts.map(|[l, t, r, b]| (r - l) * (b - t))
    }
}
