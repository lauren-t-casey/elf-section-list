use std::env;
use reqwest::blocking::get;
use goblin::elf::Elf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = env::args().nth(1).unwrap_or_default();
    let bytes = get(url)?.bytes()?;
    let elf = Elf::parse(&bytes)?;
    let total: usize = elf.section_headers.iter().map(|s| s.sh_size as usize).sum();
    println!("sections={} size={}", elf.section_headers.len(), total);
    Ok(())
}