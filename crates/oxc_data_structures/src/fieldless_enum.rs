/// Macro to define a fieldless enum with a `VARIANTS` constant listing all variants in declaration order.
///
/// ```
/// mod colors {
///     use oxc_data_structures::fieldless_enum;
///
///     fieldless_enum! {
///         #[derive(Debug, PartialEq, Eq)]
///         pub enum Color {
///             Red,
///             Green,
///             Blue,
///         }
///     }
/// }
///
/// use colors::Color;
/// assert_eq!(Color::VARIANTS, [Color::Red, Color::Green, Color::Blue]);
/// ```
#[macro_export]
macro_rules! fieldless_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident $(= $discriminant:expr)?
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $(
                $(#[$variant_meta])*
                $variant $(= $discriminant)?
            ),*
        }

        impl $name {
            /// All variants in declaration order.
            $vis const VARIANTS: [$name; <[&str]>::len(&[$(stringify!($variant)),*])] = [
                $($name::$variant),*
            ];
        }
    };
}

pub use fieldless_enum;

#[cfg(test)]
mod tests {
    #[test]
    fn declaration_order_with_explicit_discriminants() {
        const PENDING: u8 = 10;

        fieldless_enum! {
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            #[repr(u8)]
            enum Status {
                Pending = PENDING,
                Active = 1,
                Inactive = 5,
            }
        }

        assert_eq!(Status::VARIANTS, [Status::Pending, Status::Active, Status::Inactive]);
        assert_eq!(Status::Active as u8, 1);
        assert_eq!(Status::Inactive as u8, 5);
        assert_eq!(Status::Pending as u8, 10);
    }

    #[test]
    fn variant_attributes() {
        fieldless_enum! {
            #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
            enum WithDefault {
                #[default]
                First,
                Second,
            }
        }

        assert_eq!(WithDefault::default(), WithDefault::First);
        assert_eq!(WithDefault::VARIANTS, [WithDefault::First, WithDefault::Second]);
    }

    #[test]
    fn single_variant() {
        fieldless_enum! {
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            enum Unit {
                Only,
            }
        }

        assert_eq!(Unit::VARIANTS, [Unit::Only]);
    }

    #[test]
    fn zero_variants() {
        fieldless_enum! {
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            enum Never {}
        }

        assert_eq!(Never::VARIANTS, []);
    }
}
