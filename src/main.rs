mod cli;
mod validator;

use clap::Parser;

use rcli::cli::Opts;

fn main() {
    let opt = Opts::parse();
    println!("{:#?}", opt);
    println!("{:#?}", opt);
    println!("{:#?}", opt);
    println!("{:#?}", opt);
    println!("1111");
}
