fn main(){
    for i in 1..=10{
        analyze_number(i);
    }

}
fn analyze_number(num: i32){
    if num % 2 == 0 {
        println!("Number; {} is even", num);
    }else{
        println!("Number; {} is odd", num);
    }
    }
