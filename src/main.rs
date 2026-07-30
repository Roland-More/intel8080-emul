mod intel8080;
use intel8080::Intel8080;

mod instructions;


fn main() -> Result<(), u32> {
    // ---- Main class initialization ----
    let mut i8080 = Intel8080::new();
    // Load the ROM
    if let Err(_) = i8080.load_rom("roms/8080EXER.COM") {
        return Err(1);
    }

    // Mainloop
    // fetch, decode, execute loop
    loop {
        i8080.exec_next();
    }

    #[expect(unreachable_code)]
    Ok(())
}
