use macros::AutoDebug;

#[allow(dead_code)]
#[derive(AutoDebug)]
pub struct ValWrapper {
    inner: String,
    #[debug(skip)]
    nothing: (),
}

// impl ::core::fmt::Debug for ValWrapper {
//     #[inline]
//     fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
//         ::core::fmt::Formatter::debug_struct(f, "StringWrapper")
//             .field("inner", &self.inner)
//             .field("nothing", &self.nothing)
//             .finish()
//     }
// }

fn main() {}
