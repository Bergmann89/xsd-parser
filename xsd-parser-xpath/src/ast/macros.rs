//! Helper macros shared by the syntax tree modules.

/// Defines `nom` of a syntax tree node: the parser skips the whitespace and the comments in front
/// of the node before its `$body` runs.
macro_rules! impl_nom_parser {
    (
        fn $ty:ident::$name:ident ( $input:ident: &[u8] ) -> IResult<&[u8], Self>
            $body:block
    ) => {
        impl $ty {
            pub(crate) fn nom($input: &[u8]) -> IResult<&[u8], Self> {
                let $input = super::skip($input)?;

                $body
            }
        }
    };

    (
        fn $ty:ident<'a>::$name:ident ( $input:ident: &'a [u8] ) -> IResult<&'a [u8], Self>
            $body:block
    ) => {
        impl<'a> $ty<'a> {
            pub(crate) fn nom($input: &'a [u8]) -> IResult<&'a [u8], Self> {
                let $input = super::skip($input)?;

                $body
            }
        }
    };
}
