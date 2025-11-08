use macros::EnumFromDarling;

#[derive(Debug, EnumFromDarling)]
pub enum Fruit<T> {
    Apple(Variety<T>),
    Banana(),
    Watermelon(),
    Durian(),
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Variety<T> {
    val: T,
}

// 我们需要使用宏，来帮我们实现下面的代码
// impl<T> From<Variety<T>> for Fruit<T> {
//     fn from(value: Variety<T>) -> Self {
//         Direction::Apple(value)
//     }
// }

// cargo run --example fruit
fn main() {}
