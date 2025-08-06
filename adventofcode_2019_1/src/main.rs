use std::fs;
fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path) 
        .expect("Should have been able to read the file");
    
    let arr: Vec<i32> = contents
    .lines()
    .filter_map(|s| s.parse().ok()) 
    .collect();
    let res: i32 =calculate_fuel_arr(&arr);
    println!("Result {res}")
}

fn calculate_fuel_arr(mass: &Vec<i32>) -> i32{
    return mass
            .iter()
            .fold(0,|acc: i32,&x| acc + calculate_fuel_recursive(&x))
        
}

fn calculate_fuel_recursive(el:&i32)-> i32{ 
    let temp: i32 = el/3-2;
    println!("{}",temp);
    if temp < 0{
        return 0
    } else {
        return temp + calculate_fuel_recursive(&temp)
    }

}
