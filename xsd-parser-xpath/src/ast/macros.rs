//! Helper macros shared by the syntax tree modules.

macro_rules! impl_deref {
    ($type:ident $( < $lt:lifetime > )?, $target:ty) => {
        impl $( < $lt > )? ::std::ops::Deref for $type $( < $lt > )? {
            type Target = $target;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
    };
}

macro_rules! impl_deref_mut {
    ($type:ident $( < $lt:lifetime > )?, $target:ty) => {
        impl_deref!($type $( < $lt > )?, $target);

        impl$( < $lt > )? ::std::ops::DerefMut for $type $( < $lt > )? {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };
}

macro_rules! impl_nom_parser {
    (
        fn $ty:ident::$name:ident ( $input:ident: &[u8] ) -> IResult<&[u8], Self>
            $body:block
    ) => {
        impl $ty {
            pub(crate) fn nom($input: &[u8]) -> IResult<&[u8], Self>
                $body
        }
    };
    (
        fn $ty:ident<'a>::$name:ident ( $input:ident: &'a [u8] ) -> IResult<&'a [u8], Self>
            $body:block
    ) => {
        impl<'a> $ty<'a> {
            pub(crate) fn nom($input: &'a [u8]) -> IResult<&'a [u8], Self>
                $body
        }

    };

}
