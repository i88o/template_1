mod cli;
mod validator;

use clap::Parser;
use cli::Opts;

fn main() {
    let opt = Opts::parse();
     println!("{:#?}", opt);
    println!("{:#?}", opt);
}