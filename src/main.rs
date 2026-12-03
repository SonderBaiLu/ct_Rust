use clap::Parser;
// rcli csv -i input.csv -o output.json --header -d ','
#[derive(Debug, Parser)]
#[command(name = "rcli", version = "0.1.0", author = "Rust Cli")]
struct Opts {
    #[command(subcommand)]
    cmd: SubCommand,
}
#[derive(Debug, Parser)]
enum SubCommand {
    #[command(name = "csv", about = "将 CSV 转换为其他格式")]
    Csv(CsvOpts),
}
#[derive(Debug, Parser)]
struct CsvOpts {
    #[arg(short, long)]
    input: String,
    #[arg(short, long, default_value = "optput.json")]
    option: String,
    #[arg(short, long, default_value_t = ',')]
    delimiter: char,
    #[arg(short, long, default_value_t = true)]
    header: bool,
}
fn main() {
    let opts = Opts::parse();
    println!("{:?}", opts);
}
