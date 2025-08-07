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
}

// TODO: clearing what is before when new operation will happen
// TODO: deleting with name + list before delete
use crate::io_opt::{flush, read_info, read_option};
use chrono::{DateTime, Local};
use std::io::{Error, ErrorKind};
use std::process::exit;

mod io_opt {
    use std::io::{Write, stdin, stdout};

    pub fn read_info(prop: &str) -> std::io::Result<String> {
        print!("provide the {} : ", prop);
        flush();
        let mut value = String::new();

        stdin().read_line(&mut value);
        Ok(value)
    }

    pub fn read_option() -> std::io::Result<String> {
        let mut option = String::new();

        let reader = stdin().read_line(&mut option);

        Ok(option)
    }

    pub fn flush() {
        stdout().flush().unwrap();
    }
}

impl ManagerOption {
    fn view_bill_history(bills: &Vec<Bill>) {
        println!("<<< Bills History >>> ");
        for bill in bills {
            println!("bill name :{}", bill.name);
            println!("bill amount : {}", bill.amount);
            println!(
                "created_at : {}",
                bill.created_at.format("%Y-%m-%d %H:%M:%S")
            );
            println!(" ====== ");
        }
    }

    fn format_date(d :DateTime<Local>) -> String {
        d.format("%Y-%m-%d %H:%M:%S").to_string()
    }
    fn print_table(data: &Vec<Bill>) {
        for col in ["name", "amount", "created_at"] {
            print!("|| {} \t ", col);
        }
        print!("||");
        println!();

        for row in data {
            print!("|| {} \t || {} \t\t || {}|| ", row.name, row.amount, Self::format_date(row.created_at));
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
    fn delete_bill(bills: &mut Vec<Bill>) {



        Self::print_table( bills);


        let bill_name = read_info("name").unwrap();

        if bills.iter_mut().find(|bill| bill.name.as_str() == bill_name.trim()).is_some()
        {
            bills.retain(|bill| bill.name != bill_name);
        } else {
            println!("bill not found");
        }
    }

    fn lookup_bill() {
        // let mut bills_hash: HashMap<_, _> = bills
        //     .iter()
        //     .map(|bill| {
        //         (
        //             bill.name.clone(),
        //             Bill {
        //                 amount: bill.amount,
        //                 name: bill.name.clone(),
        //                 created_at: bill.created_at,
        //             },
        //         )
        //     })
        //     .collect();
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
            }
            Err(_) => {
                return Err(Error::new(ErrorKind::InvalidInput, "Amount not a number"));
            }
        }

        Ok(())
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
    println!("<<<<< Welcome To The Intractive Bill Manager >>>>>>>");
    println!("Choose An Option: ");
    println!("1=add bill");
    println!("2=list Bills");
    println!("3=Delete Bill");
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
    match option.trim().to_lowercase().as_str() {
        "1" => ManagerOption::Add,
        "2" => ManagerOption::List,
        "3" => ManagerOption::Delete,
        "5" => ManagerOption::Abort,
        _ => ManagerOption::Invalid,
    }
}
fn processed_to_operations(operation_name: ManagerOption, bills: &mut Vec<Bill>) {
    use ManagerOption::*;

    match operation_name {
        Abort => exit(0),
        List => ManagerOption::view_bill_history(&bills),
        Add => {
            let result = ManagerOption::add_bill(bills);
            match result {
                Ok(_) => {
                    println!();
                    println!("bill was added!");
                    println!();
                }
                Err(e) => {
                    eprintln!("{e}. retry again!");
                }
            }
        }
        Delete => {
            ManagerOption::delete_bill(bills)
        }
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
