//! Its notebook: a line a day, and photographs.
use super::Act;
use crate::grow::Says;
use crate::pet::Pet;

/// Sheet 56 is done: notebook, album and card are in the menu.
pub const READY: bool = false;

/// People have chosen it. `album`: only the pages with a photograph.
pub(crate) fn opens(_p: &mut Pet, _album: bool) -> Option<Box<dyn Act>> {
    None
}

pub const SAYS: Says = &[
    ("note.opens", &["不许看。……看哪页？", "写的是别人，长得像我。", "字歪，是桌子的事。", "这页没写你，就提了三次。"]),
    ("note.album", &["这张好看，可它是我。", "那时候我就这么懂事了。", "照片里那个，比我听话。", "往前翻，我会变小。"]),
    ("card.gives", &["名片给你，鸭不给。", "上面写的，都往少了说。", "编号是我，别打错。", "拿去吧，别说认识我。"]),
];
