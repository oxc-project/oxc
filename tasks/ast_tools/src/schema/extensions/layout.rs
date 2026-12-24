use std::{
    cmp::max,
    mem::{align_of, size_of},
};

use crate::schema::{
    CellDef, EnumDef, FieldDef, OptionDef, PrimitiveDef, RowDef, StructDef, TypeDef, VecDef,
};

/// The layout of a type.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Layout {
    /// Layout on 64-bit platforms
    pub layout_64: PlatformLayout,
    /// Layout on 32-bit platforms
    pub layout_32: PlatformLayout,
}

impl Layout {
    /// Create [`Layout`] from a Rust type.
    pub fn from_type<T>() -> Self {
        Self::from_size_align(
            u32::try_from(size_of::<T>()).unwrap(),
            u32::try_from(align_of::<T>()).unwrap(),
        )
    }

    /// Create [`Layout`] from a Rust type.
    pub fn from_type_with_niche_for_zero<T>() -> Self {
        let size = u32::try_from(size_of::<T>()).unwrap();
        Self::from_size_align_niche(
            size,
            u32::try_from(align_of::<T>()).unwrap(),
            Niche::new(0, size, 1, 0),
        )
    }

    /// Create [`Layout`] from `size` and `align` pair, with no niche.
    ///
    /// Layout is same for both 64-bit and 32-bit platforms.
    pub fn from_size_align(size: u32, align: u32) -> Self {
        Self {
            layout_64: PlatformLayout::from_size_align(size, align),
            layout_32: PlatformLayout::from_size_align(size, align),
        }
    }

    /// Create [`Layout`] from `size` and `align` pair, and [`Niche`].
    ///
    /// Layout is same for both 64-bit and 32-bit platforms.
    pub fn from_size_align_niche(size: u32, align: u32, niche: Niche) -> Self {
        Self {
            layout_64: PlatformLayout::from_size_align_niche(size, align, niche.clone()),
            layout_32: PlatformLayout::from_size_align_niche(size, align, niche),
        }
    }
}

/// The layout of a type on a specific platform type (64 bit or 32 bit).
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct PlatformLayout {
    pub size: u32,
    pub align: u32,
    pub niche: Option<Niche>,
}

impl PlatformLayout {
    /// Create [`PlatformLayout`] from `size` and `align` pair, with no niche.
    pub fn from_size_align(size: u32, align: u32) -> Self {
        Self { size, align, niche: None }
    }

    /// Create [`PlatformLayout`] from `size` and `align` pair, and [`Niche`].
    pub fn from_size_align_niche(size: u32, align: u32, niche: Niche) -> Self {
        Self { size, align, niche: Some(niche) }
    }
}

/// Niche that a type has.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Niche {
    /// Byte offset of the niche from start of type
    pub offset: u32,
    /// Size of the niche in bytes
    pub size: u32,
    /// Number of values at start of range
    pub count_start: u32,
    /// Number of values at end of range
    pub count_end: u32,
    /// `true` if niche is a non-null pointer (e.g. `NonNull`, `ArenaRow`, `Vec`, `&str`).
    /// The only invalid value of a pointer is 0 (null).
    pub is_pointer: bool,
}

impl Niche {
    /// Create new [`Niche`], which is not a pointer.
    pub fn new(offset: u32, size: u32, count_start: u32, count_end: u32) -> Self {
        Self { offset, size, count_start, count_end, is_pointer: false }
    }

    /// Create new [`Niche`] for a non-null pointer.
    pub fn new_pointer(offset: u32, size: u32) -> Self {
        Self { offset, size, count_start: 1, count_end: 0, is_pointer: true }
    }

    /// Get size of largest niche range (start or end)
    pub fn count_max(&self) -> u32 {
        max(self.count_start, self.count_end)
    }

    /// Get the value rustc reserves when consuming one value from the [`Niche`].
    pub fn value(&self) -> u128 {
        let max_value = match self.size {
            1 => u128::from(u8::MAX),
            2 => u128::from(u16::MAX),
            4 => u128::from(u32::MAX),
            8 => u128::from(u64::MAX),
            16 => u128::MAX,
            size => panic!("Invalid niche size: {size}"),
        };
        let valid_start = u128::from(self.count_start);
        let valid_end = max_value - u128::from(self.count_end);
        let next_up = valid_end.wrapping_add(1) & max_value;

        // rust-lang/rust#155473 changed `Niche::reserve(1)` to select the invalid endpoint
        // whose sign-extended integer has the smallest absolute value, preferring the value
        // below `valid_start` on a tie. rustc deliberately excludes the `0..=1` valid range as
        // a workaround for an `Option<bool>` miscompilation, so that range still uses `2`.
        if valid_start == 0 && valid_end == 1 {
            return next_up;
        }

        let next_down = valid_start.wrapping_sub(1) & max_value;
        let sign_bit = (max_value >> 1) + 1;
        let signed_abs = |value: u128| {
            if value < sign_bit { value } else { ((!value) & max_value) + 1 }
        };

        if signed_abs(next_down) <= signed_abs(next_up) { next_down } else { next_up }
    }
}

/// Offset of a struct field.
#[derive(Clone, Copy, Default, Debug)]
#[expect(clippy::struct_field_names)]
pub struct Offset {
    /// Offset in bytes on 64-bit platforms
    pub offset_64: u32,
    /// Offset in bytes on 32-bit platforms
    pub offset_32: u32,
    /// Index of field in memory layout order.
    /// Order of `offset_64` / `offset_32` is not sufficient to determine layout order whenever ZST fields are present,
    /// since they may share an offset with each other or with non-ZST fields.
    pub layout_index: u32,
}

/// Trait to get layout of a type.
pub trait GetLayout {
    /// Get [`Layout`] for type.
    fn layout(&self) -> &Layout;

    /// Get [`PlatformLayout`] for type on 32-bit platform.
    fn layout_32(&self) -> &PlatformLayout {
        &self.layout().layout_32
    }

    /// Get [`PlatformLayout`] for type on 64-bit platform.
    fn layout_64(&self) -> &PlatformLayout {
        &self.layout().layout_64
    }

    /// Get [`PlatformLayout`] for type on specified platform.
    fn platform_layout(&self, is_64: bool) -> &PlatformLayout {
        if is_64 { self.layout_64() } else { self.layout_32() }
    }
}

impl GetLayout for TypeDef {
    fn layout(&self) -> &Layout {
        match self {
            TypeDef::Struct(def) => &def.layout,
            TypeDef::Enum(def) => &def.layout,
            TypeDef::Primitive(def) => &def.layout,
            TypeDef::Option(def) => &def.layout,
            TypeDef::Row(def) => &def.layout,
            TypeDef::Vec(def) => &def.layout,
            TypeDef::Cell(def) => &def.layout,
            TypeDef::Pointer(def) => &def.layout,
        }
    }
}

macro_rules! impl_get_layout {
    ($ty:ident) => {
        impl GetLayout for $ty {
            fn layout(&self) -> &Layout {
                &self.layout
            }
        }
    };
}

impl_get_layout!(StructDef);
impl_get_layout!(EnumDef);
impl_get_layout!(PrimitiveDef);
impl_get_layout!(OptionDef);
impl_get_layout!(RowDef);
impl_get_layout!(VecDef);
impl_get_layout!(CellDef);

/// Trait to get offset of a struct field.
pub trait GetOffset {
    /// Get [`Offset`] for struct field.
    fn offset(&self) -> Offset;

    /// Get offset for struct field on 32-bit platform.
    fn offset_32(&self) -> u32 {
        self.offset().offset_32
    }

    /// Get offset for struct field on 64-bit platform.
    fn offset_64(&self) -> u32 {
        self.offset().offset_64
    }

    /// Get offset for struct field on specified platform.
    fn platform_offset(&self, is_64: bool) -> u32 {
        if is_64 { self.offset_64() } else { self.offset_32() }
    }
}

impl GetOffset for FieldDef {
    fn offset(&self) -> Offset {
        self.offset
    }
}
