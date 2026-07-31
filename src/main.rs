mod intel8080;
use intel8080::Intel8080;
#[expect(unused_imports)]
use intel8080::B;
#[expect(unused_imports)]
use intel8080::C;
#[expect(unused_imports)]
use intel8080::D;
#[expect(unused_imports)]
use intel8080::E;
#[expect(unused_imports)]
use intel8080::H;
#[expect(unused_imports)]
use intel8080::L;
#[expect(unused_imports)]
use intel8080::M;
use intel8080::A;

mod instructions;

use std::time::Instant;
use std::time::Duration;

const FRAME_TIME: Duration = Duration::from_secs((1.0/60.0) as u64);


fn main() -> Result<(), u32> {
    // ---- Main class initialization ----
    let mut i8080 = Intel8080::new();
    // Load the ROM
    if let Err(_) = i8080.load_rom("roms/8080EXER.COM") {
        return Err(1);
    }
    // Mainloop
    // fetch, decode, execute loop
    let mut run = true;
    // Track the absolute target time for the END of the current frame
    let mut next_frame_time = Instant::now() + FRAME_TIME;
    while run {
        // Cycles are accumulated before sleeping because
        // to save performance, since rendering is at 60FPS,
        // it makes no visual difference
        let mut cycles_this_frame = 0;
        // 2MHz CPU / 60 FPS = ~33,333 cycles per frame
        while cycles_this_frame < 33333 {
            // Execute the instruction and return how many T-states it took
            let cycles_taken = i8080.exec_next();
            if cycles_taken >= 0 {
                cycles_this_frame += cycles_taken;
            } else {
                run = false;
                break;
            }
        }
        // Sleep to match the microprocessor's
        // expected elapsed time
        let now = Instant::now();
        if now < next_frame_time {
            spin_sleep::sleep(next_frame_time - now);
        }
        // Advance the target time strictly by one frame duration.
        // This prevents time drift because it doesn't care how long
        // the sleep actually took.
        next_frame_time += FRAME_TIME;
    }

    Ok(())
}
