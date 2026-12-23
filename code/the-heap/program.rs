fn main() {
    let boats: usize = 5;
    {
        let places = vec![0; boats].into_boxed_slice();
        println!("{}", places.len());
    }
    println!("{boats}");
}
