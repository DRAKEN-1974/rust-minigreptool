use std::env;
use std::fs;


struct Config{
    query :String,
    filename :String,
}
impl Config{
    fn new (args:&[String])->Config{
        let query = args[1].clone();
        let filename = args[2].clone();
        Config { query, filename }

    }
}
fn main (){
    let args :Vec<String>=env::args().collect();
    let config= Config::new(&args);
    println!("We are searching for the query {} in the file {}",config.query,config.filename);
    run(config);
}
fn run (config:Config){
let contents =fs::read_to_string(config.filename).expect("Should have read the file ");
println!("The text is \n{}",contents);
let results=search(&config.query,&contents);

for line in results{
    println!("{}",line);
}

}

fn search<'a>(query:&str,contents:&'a str)->Vec<&'a str>{
    let mut results = Vec::new();

    for line in contents.lines(){
        if line.contains(query){
            results.push(line);
        }

    }
    results
}