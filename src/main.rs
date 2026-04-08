use std::fs;
use std::io::{self,Write};
fn load_tasks()->Vec<String> {
    let data=fs::read_to_string("tasks.txt").unwrap_or(String::new());
    data.lines().map(|line| line.to_string()).collect()
}
fn save_tasks(tasks:&Vec<String>){
     let data=tasks.join("\n");
     fs::write("tasks.txt",data).expect("Unable to write file");
}
fn add_tasks(tasks:&mut Vec<String>){
  let mut input= String::new();
  println!("Enter task:");
  io::stdin().read_line(&mut input).expect("Failed");
  tasks.push(input.trim().to_string());
  println!("Task added!");
}
fn view_tasks(tasks: &Vec<String>){
    if tasks.is_empty(){
        println!("No tasks found.");
    }
    else{
        for(i,task)in tasks.iter().enumerate(){
            println!("{}:{}",i+1,task);
        }
    }
}
fn delete_tasks(tasks:&mut Vec<String>){
    let mut input=String::new();
    println!("Enter task to delete:");
    io::stdin().read_line(&mut input).expect("Failed");
    let index:usize=input.trim().parse().unwrap_or(0);
    if index==0||index>tasks.len(){
        println!("Invalid index");
    }
    else{
        tasks.remove(index-1);
        println!("Task removed!");
    }
}

fn main(){
    let mut tasks=load_tasks();
    loop{
        println!("\n----TODO APP---");
        println!("1.Add Task");
        println!("2.View Tasks");
        println!("3.Delete Task");
        println!("4.Exit");
        print!("Choose option: ");
        io::stdout().flush().unwrap();
        let mut choice=String::new();
        io::stdin().read_line(&mut choice).expect("Failed");
        match choice.trim(){
             "1"=>add_tasks(&mut tasks),
             "2"=>view_tasks(&tasks),
             "3"=>delete_tasks(&mut tasks),
             "4"=>{
                save_tasks(&tasks);
                println!("Goodbye");
                break;
             }
             _=>println!("invalid choice"),
        }
    }
}