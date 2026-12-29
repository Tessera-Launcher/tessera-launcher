pub const GAP: f32 = 6.0;

pub const THRESHOLD: f32 = 4.0;

#[derive(Debug, Clone, Copy)]
pub struct TabDrag {
    pub id: u64,
    pub start: f32,
    pub left: f32,
    pub origin: Option<f32>,
    pub moved: bool,
}

pub fn left_of(tabs: &[(u64, f32)], id: u64) -> Option<f32> {
    let index = tabs.iter().position(|tab| tab.0 == id)?;
    Some(GAP + tabs[..index].iter().map(|tab| tab.1 + GAP).sum::<f32>())
}

pub fn place(tabs: &[(u64, f32)], id: u64, wanted: f32) -> (f32, usize) {
    let total: f32 = tabs.iter().map(|tab| tab.1 + GAP).sum();
    let width = tabs.iter().find(|tab| tab.0 == id).map_or(0.0, |tab| tab.1);
    let left = wanted.clamp(GAP, (total - width).max(GAP));
    let mut slot = GAP;
    let mut index = 0;
    for tab in tabs.iter().filter(|tab| tab.0 != id) {
        if left <= slot + (tab.1 + GAP) / 2.0 {
            break;
        }
        slot += tab.1 + GAP;
        index += 1;
    }
    (left, index)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABS: [(u64, f32); 3] = [(1, 100.0), (2, 200.0), (3, 100.0)];

    #[test]
    fn moves_after_passing_half_of_neighbor() {
        assert_eq!(place(&TABS, 1, 6.0).1, 0);
        assert_eq!(place(&TABS, 1, 108.0).1, 0);
        assert_eq!(place(&TABS, 1, 112.0).1, 1);
        assert_eq!(place(&TABS, 1, 280.0).1, 2);
    }

    #[test]
    fn stays_inside_the_strip() {
        assert_eq!(place(&TABS, 3, -500.0), (6.0, 0));
        assert_eq!(place(&TABS, 1, 900.0), (318.0, 2));
        assert_eq!(left_of(&TABS, 3), Some(318.0));
    }
}
