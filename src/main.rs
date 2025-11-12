use clap::CommandFactory;
use clap::Parser;
use std::io::Write;
use std::process::Stdio;
use colored::Colorize;
use std::process::Command;
use std::time::Duration;

#[derive(Parser)]
struct App {
    #[arg(short, long, default_value_t = 500)]
    delay: u64,
    #[arg(short, long)]
    max_retries: Option<u64>,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
    command: Vec<String>
}

fn main() {
    let app = App::parse();
    let name = App::command().get_name().to_owned();

    let (program, args) = app.command.split_first().expect("Expected command");
    let mut c: u64 = 0;

    loop {
        c = c.saturating_add(1);
        let mut cmd = Command::new(program);
        cmd.args(args);
        cmd.stdin(Stdio::inherit());
        cmd.stdout(Stdio::inherit());
        cmd.stderr(Stdio::inherit());

        let res = cmd.spawn().expect("Could not spawn process").wait().expect("Couldn't wait?");
        if res.success() || app.max_retries.map_or_else(|| false, |m| c >= m ){
            break;
        }

        println!("{} {}", format!("[{}] ", &name).yellow(), format!("{} exited with {}, waiting {}ms... (attempt #{})", &program, res.code().unwrap_or(-1), app.delay, c).red() );
        std::thread::sleep(Duration::from_millis(app.delay));
        // clear screen and set cursor to top-left 
        print!("\x1B[2J\x1B[1;1H");
        std::io::stdout().flush().unwrap();
    }
}

