use macros::EnumFromDarling;

#[derive(Debug, EnumFromDarling)]
pub enum Direction {
    Up(DirectUp),
    Down,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct DirectUp {
    val: i32,
}

// 我们需要使用宏，来帮我们实现下面的代码
// impl From<DirectUp> for Direction {
//     fn from(value: DirectUp) -> Self {
//         Direction::Up(value)
//     }
// }

// cargo run --example direction
fn main() {
    let up: Direction = DirectUp { val: 1 }.into();
    println!("{:?}", up);
}
