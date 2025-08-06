use std::fs;
fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path) 
        .expect("Should have been able to read the file");
    let mut arr: Vec<i32> = contents
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    let mut index = 0;

    while index < arr.len(){
        if arr[index] == 1 {
           index = case_with_position_one(&mut arr, index) as usize;
        }
        if arr[index] == 2 {
             index = case_with_position_two(&mut arr, index) as usize;
        }
        if arr[index] == 99 {
            break;
        }else if arr[index] != 1 && arr[index] != 2&&arr[index] != 99{
            index +=1
        }
        println!("Значение: {}, Индекс{}",arr[index], index );
    }
        println!("Результат: [{}]", arr.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));

}
fn case_with_position_one(data: &mut Vec<i32>, position: usize) -> i32 {
    let mut sum = 0;
    let mut second_value = 0;
    
    // println!("Input: [{}]", data.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
    for  index in position..data.len() {
        let value = data[index];
        if index - position == 1 {
            second_value = data[value as usize];
        }
        if index - position == 2 {
            sum = second_value + data[value as usize];
        }
        if index - position == 3 {
            if let Some(target) = data.get_mut(value as usize) {
            // println!("Индекс {} , заменяемое значение {}", value,target);

            *target = sum;
        } else {
            println!("Индекс {} вне границ", value);
        }
        if index - position > 3{
            break;
            
            }
        }
        // println!("index: {} , value: {} , sum: {}, second_value: {}, position: {}",index ,value,sum,second_value, position);
    
    }
    
    // println!("Результат: [{}]", data.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
    return position as i32 + 4;
}


fn case_with_position_two(data: &mut Vec<i32>, position: usize) -> i32{
    let mut multiple = 0;
    let mut second_value = 0;
    
    // println!("Input: [{}]", data.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
    for  index in position..data.len() {
        let value = data[index];
        if index - position == 1 {
            second_value = data[value as usize];
        }
        if index - position == 2 {
            multiple = second_value * data[value as usize];
        }
        if index - position == 3 {
            if let Some(target) = data.get_mut(value as usize) {
            *target = multiple;
        } else {
            println!("Индекс {} вне границ", value);
        }
        if index - position > 3{
            break;
            
            }
        }
        // println!("index: {} , value: {} , multiple: {}, second_value: {}, position: {}",index ,value,multiple,second_value, position);
    
    }
    
    // println!("Результат: [{}]", data.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
    return position as i32 + 4;
}

fn findNounVerb(data:Vec<i32>){
    
}