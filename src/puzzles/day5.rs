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
    if puzzle_num == 1 {
        // Do nothing, steer later
    }

    let mut op_vec: Vec<Operation> = vec![];

    for line in input.map_while(Result::ok) {
        let ops = line.split(' ');
        for op in ops {
            op_vec.push(get_oper(op.to_string()));
            // v.push(NumCount { num: (line_val), count: (1) }),
        }
    }

    dbg!(op_vec);
    // create and populate vector of operations
    // loop through all for single, then do multiples up to N


    42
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

    let mut new_total: String = total.clone();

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
    total
}
