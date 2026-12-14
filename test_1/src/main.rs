fn main() {
    let a: i32 = 5;
    let mut b: i32;
    let mut last: i32 = 0;
    for a in a..=10{
        b = test(a);
        println!("delta is {}", b - last);
        last = b;
    }

}

fn test (length: i32) -> i32 {
    let a: i32 = 1;
    let b: i32 = 2;
    let mut c: i32 = a+b;
    for _ in 1..=length {
        c += c * (a+b);
    }
    println!("variable is {}", c);
    c
}