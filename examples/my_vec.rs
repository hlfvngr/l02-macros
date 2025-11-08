#[macro_export]
macro_rules! my_vec {
    // 逗号是重复之间的分隔符，不是可选后缀。
    ($($x:expr),*) => {

            vec![$($x),*]

    };
}

fn main() {
    let v = my_vec![1, 2, 3];
    println!("my_vec: {:?}", v);
}
