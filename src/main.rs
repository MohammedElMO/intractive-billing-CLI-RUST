#[derive(Debug, Clone)]
struct Bill {
    name: String,
    amount: f64,
    created_at: DateTime<Local>,
}
enum ManagerOption {
    Add,
    List,
    Delete,
    Abort,
    Invalid,
    Edit,
}

use std::collections::HashMap;
// TODO: clearing what is before when new operation will happen

use crate::io_opt::{flush, read_info, read_option};
use chrono::{DateTime, Local};
use std::process::exit;

mod io_opt {
    use std::io::{Write, stdin, stdout};
    use std::process::exit;

    pub fn read_info(message: &str) -> std::io::Result<String> {
        print!("{} ", message);
        flush();
        let mut value = String::new();

        let reader = stdin().read_line(&mut value);

        if reader.is_err() {
            println!("Error reading input!");
            exit(1);
        }
        Ok(value)
    }

    pub fn read_option() -> std::io::Result<String> {
        let mut option = String::new();

        let reader = stdin().read_line(&mut option);

        if reader.is_err() {
            println!("Error reading input");
            exit(0);
        }

        Ok(option.trim().to_string())
    }

    pub fn flush() {
        stdout().flush().unwrap();
    }
}

impl ManagerOption {
    fn view_bill_history(bills: &Vec<Bill>) {
        println!("<<< Bills History >>> ");
        Self::print_table(bills);
    }

    fn format_date(d: DateTime<Local>) -> String {
        d.format("%Y-%m-%d %H:%M:%S").to_string()
    }
    fn print_table(data: &Vec<Bill>) {
        for col in ["name", "amount", "created_at"] {
            print!("|| {} \t ", col);
        }
        print!("||");
        println!();

        for row in data {
            print!(
                "|| {} \t || {} \t\t || {}|| ",
                row.name,
                row.amount,
                Self::format_date(row.created_at)
            );
            println!();
        }
    }

    fn list_bills(bills: &Vec<Bill>) {
        for bill in bills {
            println!(" ====== ");
            println!("bill name :{}", bill.name);
            println!("bill amount : {}", bill.amount);
            println!(
                "created_at : {}",
                bill.created_at.format("%Y-%m-%d %H:%M:%S")
            );
            println!(" ====== ");
        }
    }


    fn delete_bill(bills: &mut Vec<Bill>) -> std::io::Result<()> {
        Self::print_table(bills);

        let bill_name = read_info("name")?;

        let mut bills_hash:HashMap<&str,Bill> = bills.iter().map(|bill| (bill.name.as_str(), bill.clone())).collect();



        if bills_hash.remove(bill_name.trim()).is_some() {

            *bills = bills_hash.values().cloned().collect::<Vec<Bill>>();
            println!("Bills have been deleted");

        } else {
            println!("bill not found");
        }
        Ok(())
    }

    fn lookup_bill(bills: &Vec<Bill>, bill_name: &str) -> Option<Bill> {
        let mut bills_hash: HashMap<&str, _> = bills
            .iter()
            .map(|bill| (bill.name.as_str(), bill.clone()))
            .collect();

        bills_hash.get(bill_name).cloned()
    }

    fn edit_bill(bills: &mut Vec<Bill>) -> std::io::Result<()> {
        Self::print_table(bills);

        let bill_name = read_info("select a name of the bill to edit: ")?;

        let bill = Self::lookup_bill(bills, bill_name.trim());

        match bill {
            None => {
                println!("bill not found");
            }
            Some(default_bill) => {
                let new_bill_name =
                    read_info("provide the new name : ").unwrap_or(default_bill.name);

                let bill_amount_str = match read_info("provide the new amount : ") {
                    Ok(s) if !s.trim().is_empty() => s,
                    _ => default_bill.amount.to_string(),
                };

                let bill_amount = bill_amount_str.trim().parse();

                match bill_amount {
                    Ok(amount) => {
                        bills.retain(|bill| bill.name != bill_name.trim());

                        let new_bill = Bill {
                            name: new_bill_name,
                            amount,
                            created_at: (Local::now()),
                        };

                        bills.push(new_bill);
                        println!();
                        println!("bill name:{} was updated!", bill_name);
                        println!();
                    }
                    Err(err) => {
                        eprintln!("Amount must be a number");
                    }
                }
            }
        }
        Ok(())
    }
    fn add_bill(bills: &mut Vec<Bill>) -> std::io::Result<()> {
        let name = read_info("name")?.trim().to_string();
        let amount = read_info("amount")?;

        let _amount = amount.trim().parse::<f64>();

        match _amount {
            Ok(value) => {
                bills.push(Bill {
                    amount: value,
                    name: name.clone(),
                    created_at: Local::now(),
                });
                println!();
                println!("bill was added!");
                println!();
            }
            Err(_) => {
                eprintln!("Amount not a number. retry again!");
            }
        }

        Ok(())
    }


    fn navigate_back(bills: &mut Vec<Bill>)  {
       start(bills);
    }
}

impl Bill {
    fn new(name: String, amount: f64) -> Self {
        Self {
            name,
            amount,
            created_at: Local::now(),
        }
    }
}

fn display_menu() {
    println!("<<<<< Welcome To The Interactive Bill Manager >>>>>>>");
    println!("Choose An Option: ");
    println!("1=add bill");
    println!("2=list Bills");
    println!("3=Delete Bill");
    println!("4=Edit Bill");
    println!("5=Exit");
}

fn validate_option(option: std::io::Result<String>) -> String {
    if option.is_ok() {
        option.unwrap()
    } else {
        println!("Error while reading... ");
        exit(1);
    }
}
fn define_option(option: String) -> ManagerOption {
    // convert the option from a string to an acctual operation
    // Add,List...
    match option.to_lowercase().trim() {
        "1" => ManagerOption::Add,
        "2" => ManagerOption::List,
        "3" => ManagerOption::Delete,
        "4" => ManagerOption::Edit,
        "5" => ManagerOption::Abort,
        _ => ManagerOption::Invalid,
    }
}
fn processed_to_operations(operation_name: ManagerOption, bills: &mut Vec<Bill>) {
    use ManagerOption::*;

    match operation_name {
        Abort => exit(0),
        List => ManagerOption::view_bill_history(&bills),
        Add => ManagerOption::add_bill(bills).expect("REASON add"),
        Delete => ManagerOption::delete_bill(bills).expect("REASON delete"),
        Edit => {
            ManagerOption::edit_bill(bills).expect("REASON edit") },
        Invalid => {
            println!("Invalid operation retry");
            retry(bills)
        }
    }
}

fn ask_user() {
    print!("you choice is : ");
    flush();
}

fn start(bills: &mut Vec<Bill>) {
    // display mennu -> ask user -> user select -> exec opration if valid option -> opt finishs -> go to menu again -> ask user option

    display_menu();
    ask_user();

    while let selected_choice = read_option() {
        let choice = validate_option(selected_choice);

        processed_to_operations(define_option(choice), bills);

        display_menu();
        ask_user();
    }
}

fn retry(bills: &mut Vec<Bill>) {
    start(bills)
}

fn main() {
    let mut bills = Vec::<Bill>::new();
    bills.push(Bill::new("Bill1".to_string(), 10.0));

    start(&mut bills);
}
