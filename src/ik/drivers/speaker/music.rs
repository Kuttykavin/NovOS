use crate::speaker;
use spin::Mutex;

pub static IS_PLAYING: Mutex<bool> = Mutex::new(false);
static mut MUSIC_STATE: MusicState = MusicState {
    note_index: 0,
    tick_start: 0,
};

struct MusicState {
    note_index: usize,
    tick_start: u64,
}

// Continuous Engine Idle Sequence (Cammed GTR)
// Frequency in Hz, duration in ticks (assuming 300,000 tick divisor, ~30 FPS)
const MELODY: &[(u32, u64)] = &[
    (40, 2),  // Deep chug
    (55, 2),  // slightly higher
    (35, 3),  // deeper and longer
    (0,  1),  // Rest (creates the "lumpy" cam sound)
    (45, 2),  
    (60, 2),  
    (40, 3),  
    (0,  1),  
];

pub fn play() {
    *IS_PLAYING.lock() = true;
    unsafe {
        MUSIC_STATE.note_index = 0;
        MUSIC_STATE.tick_start = 0; // will be updated on next tick
    }
}

pub fn stop() {
    *IS_PLAYING.lock() = false;
    speaker::stop_tone();
}

pub fn tick(current_tick: u64) {
    if !*IS_PLAYING.lock() {
        return;
    }

    unsafe {
        if MUSIC_STATE.note_index >= MELODY.len() {
            // Loop the melody
            MUSIC_STATE.note_index = 0;
            MUSIC_STATE.tick_start = current_tick;
        }

        if MUSIC_STATE.tick_start == 0 {
            MUSIC_STATE.tick_start = current_tick;
        }

        let (freq, dur) = MELODY[MUSIC_STATE.note_index];

        if current_tick >= MUSIC_STATE.tick_start + dur {
            // Move to next note
            MUSIC_STATE.note_index += 1;
            MUSIC_STATE.tick_start = current_tick;
            
            if MUSIC_STATE.note_index < MELODY.len() {
                let (next_freq, _) = MELODY[MUSIC_STATE.note_index];
                if next_freq == 0 {
                    speaker::stop_tone();
                } else {
                    speaker::play_tone(next_freq, 0); // Play indefinitely, we control stop
                }
            }
        } else if freq != 0 {
            // Ensure tone is playing
            speaker::play_tone(freq, 0);
        }
    }
}
