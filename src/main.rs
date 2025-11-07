use anyhow::Result;
use clap::Parser;
use keyfinder::{detect_key_from_file, KeyNotation};

#[derive(Parser)]
#[command(name = "keyfinder")]
#[command(about = "Musical key detection for audio files", long_about = None)]
struct Args {
    /// Audio file to analyze
    file: String,

    /// Key notation format
    #[arg(short, long, value_enum, default_value_t = KeyNotation::Standard)]
    notation: KeyNotation,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let key_str = detect_key_from_file(&args.file, args.notation)?;

    // Only output if not silence (rule 12: Be quiet!)
    if key_str != "" {
        println!("{}", key_str);
    }

    Ok(())
}
