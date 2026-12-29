/// How fast an association ages out of relevance. Per cookbook §2.4 bits
/// 12–17. Scale-gapped encoding (raws 0/16/32/48); every other raw is an
/// intentional sentinel that falls back to `Pinned`. Ordering runs
/// pinned < slow < normal < fast — increasing decay speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum AssociationDecayClass {
    Pinned = 0,
    Slow = 16,
    Normal = 32,
    Fast = 48,
}
