use macros::AutoDeref;

#[allow(dead_code)]
#[derive(Debug, AutoDeref)]
#[deref(field = "inner", mutable = true)]
pub struct StringWrapper {
    inner: String,
    nothing: (),
}

// impl Deref for StringWrapper {
//     type Target = String;

//     fn deref(&self) -> &Self::Target {
//         &self.inner
//     }
// }

// impl DerefMut for StringWrapper {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.inner
//     }
// }

// cargo run --example auto_deref
// cargo expand --example auto_deref
fn main() {}
