use clap::Parser as ClapParser;

#[derive(ClapParser, Debug)]
#[command(
    name = "xnmlc",
    version,
    about = "eXtended Non-Markup Language compiler"
)]
pub struct Cli {
    pub input: String,
}
