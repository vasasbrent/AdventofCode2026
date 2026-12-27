use std::fs::File;
use std::io::BufReader;
use std::io::Lines;

type Func = fn(total: String, operand1: u32, operand2: u32) -> String ;

#[derive(Debug)]
struct Operation {
    function: Func,
    op1: u32,
    op2: u32,
}

// Day 5 Puzzle Entry
pub fn day5(puzzle_num: u8, input: Lines<BufReader<File>>) -> usize {
    let max_ops: u16;

    if puzzle_num == 1 {
        max_ops = 3;
    } else {
        max_ops = 10000;
    }

    // create and populate vector of operations
    let mut op_vec: Vec<Operation> = vec![];

    for line in input.map_while(Result::ok) {
        let ops = line.split(' ');
        for op in ops {
            op_vec.push(get_oper(op.to_string()));
        }
    }

    let mut possible_vals: Vec<String> = vec![];

    execute_ops(&op_vec, &mut possible_vals, max_ops - 1, "0".to_string());

    possible_vals.sort();

    //dbg!(&possible_vals);
    dbg!(&possible_vals.len());

    let mut final_val: usize = 0;
    for i in possible_vals.iter() {
        final_val = final_val + i.parse::<usize>().unwrap();
    }

    final_val
}

fn execute_ops(op_vec: &Vec<Operation>, possible_vals: &mut Vec<String>, num_ops: u16, total: String) {
    //println!("Entered execute_ops() with {} ops to go!", num_ops);
    for operation in op_vec.iter() {
        let final_val = (operation.function)(total.clone(), operation.op1, operation.op2);

        if final_val.len() > 4 || total == final_val {
            //println!("{} too long or matched {}", final_val, total);
            continue;
        }

        if !possible_vals.contains(&final_val){
            possible_vals.push(final_val.clone());
            //println!("{} added to list", final_val);
        } else {
            //println!("{} already in list", final_val);
            continue;
        }

        if num_ops != 0 {
            execute_ops(op_vec, possible_vals, num_ops - 1, final_val);
        }
    }
}

fn get_oper(op: String) -> Operation {
    if op.contains("/") {
        return Operation { function: (divide),
            op1: op.chars().nth(2).unwrap().to_digit(10).unwrap(),
            op2: 0 }
    } else if op.contains("bksp") {
        return Operation { function: (divide),
            op1: 10,
            op2: 0 }
    } else if op.contains("*") {
        return Operation { function: (multiply),
            op1: op.chars().nth(2).unwrap().to_digit(10).unwrap(),
            op2: 0 }
    } else if op.contains("->") {
        return Operation { function: (replace),
            op1: op.chars().nth(1).unwrap().to_digit(10).unwrap(),
            op2: op.chars().nth(4).unwrap().to_digit(10).unwrap() }
    } else if op.contains("oct") {
        return Operation { function: (octal),
            op1: 0,
            op2: 0 }
    } else {
        return Operation { function: (append),
            op1: op.chars().nth(1).unwrap().to_digit(10).unwrap(),
            op2: 0 };
    }
}

fn append(total: String, operand1: u32, _operand2: u32) -> String {
    if total == "0" && operand1 == 0 {
        return total;
    }

    let mut new_total: String;

    if total == "0" {
        new_total = "".to_string();
    } else {
        new_total = total.clone();
    }

    new_total.push(char::from_digit(operand1, 10).unwrap());

    new_total
}

fn divide(total: String, operand1: u32, _operand2: u32) -> String {
    let input_val = total.parse::<u32>().unwrap();

    let new_val = input_val / operand1;
    let mut new_total: String = "".to_owned();

    new_total.push_str(&new_val.to_string());

    new_total
}

fn multiply(total: String, operand1: u32, _operand2: u32) -> String {
    let input_val = total.parse::<u32>().unwrap();

    let new_val = input_val * operand1;
    let mut new_total: String = "".to_owned();

    new_total.push_str(&new_val.to_string());

    new_total
}

fn replace(total: String, operand1: u32, operand2: u32) -> String {
    let new_total: String = total.replace(&operand1.to_string(), &operand2.to_string());

    new_total
}

fn octal(total: String, _operand1: u32, _operand2: u32) -> String {
    let input_val: i32 = total.parse::<i32>().unwrap();
    format!("{input_val:o}")
}
