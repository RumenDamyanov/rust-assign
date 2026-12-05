/// Integer cost the solvers can add, negate, and order.
///
/// The built-in signed and unsigned integers are implemented. Values travel
/// through `i128` while a solver runs, and the total is converted back.
/// Fractional costs should be scaled first, for example to milliseconds or cents.
pub trait Weight: Copy + Ord + Eq + std::fmt::Debug + Send + Sync + 'static {
    /// Convert one cost into the working integer.
    fn to_i128(self) -> Option<i128>;

    /// Convert a working integer back into this cost type.
    fn try_from_i128(value: i128) -> Option<Self>;

    /// The additive identity, used as the total of an empty assignment.
    fn zero() -> Self;
}

macro_rules! impl_weight_from {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Weight for $ty {
                fn to_i128(self) -> Option<i128> {
                    i128::try_from(self).ok()
                }

                fn try_from_i128(value: i128) -> Option<Self> {
                    Self::try_from(value).ok()
                }

                fn zero() -> Self {
                    0
                }
            }
        )+
    };
}

impl_weight_from!(i8, i16, i32, i64, i128, u8, u16, u32, u64);
