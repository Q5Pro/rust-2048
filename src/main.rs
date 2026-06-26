//! rust-2048: Terminal 2048 oyunu, Rust ile, sıfır harici bağımlılıkla.
//! Hareket mantığı, her yönü "sola kaydır" temel operasyonuna indirgeyen
//! transpose/reverse yaklaşımını kullanır (basit 90 derece rotasyon
//! sütun sırasını ters çevirebileceğinden bilinçli olarak tercih
//! edilmiştir).
//!
//! Kullanım:
//!     cargo run --release
//!
//! Kontroller:
//!     W/A/S/D veya ok tuşları : Kaydır
//!     R                        : Yeniden başlat
//!     Q                        : Çıkış

use std::io::{self, Read, Write};
use std::process::Command;

const SIZE: usize = 4;

type Grid = [[u32; SIZE]; SIZE];

/// Sanal tuş kodları. Hem WASD hem ok tuşları bu ortak kümeye eşlenir,
/// böylece ana döngüde çakışma olmadan tek bir switch ile işlenir.
#[derive(PartialEq, Clone, Copy)]
enum Key {
    Up,
    Down,
    Left,
    Right,
    Restart,
    Quit,
    Unknown,
}

struct Game {
    grid: Grid,
    score: u32,
    best: u32,
    won: bool,
    game_over: bool,
    rng_state: u64,
    #[cfg(test)]
    spawn_disabled: bool,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut game = Game {
            grid: [[0; SIZE]; SIZE],
            score: 0,
            best: 0,
            won: false,
            game_over: false,
            rng_state: seed,
            #[cfg(test)]
            spawn_disabled: false,
        };
        game.spawn_tile();
        game.spawn_tile();
        game
    }

    /// Basit bir lineer kongrüent üretici (LCG) — harici "rand" crate'i
    /// kullanmadan rastgelelik için.
    fn next_rand(&mut self) -> u64 {
        self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.rng_state
    }

    fn empty_cells(&self) -> Vec<(usize, usize)> {
        let mut cells = Vec::new();
        for r in 0..SIZE {
            for c in 0..SIZE {
                if self.grid[r][c] == 0 {
                    cells.push((r, c));
                }
            }
        }
        cells
    }

    fn spawn_tile(&mut self) {
        #[cfg(test)]
        if self.spawn_disabled {
            return;
        }
        let empty = self.empty_cells();
        if empty.is_empty() {
            return;
        }
        let idx = (self.next_rand() as usize) % empty.len();
        let (r, c) = empty[idx];
        let value = if self.next_rand() % 10 == 0 { 4 } else { 2 };
        self.grid[r][c] = value;
    }

    /// Bir satırı (sıfırları çıkarıp) sola sıkıştırır, ardından bitişik
    /// aynı değerleri birleştirir. (kazanılan_puan, yeni_satır,
    /// değişti_mi) döner.
    fn compress_and_merge(row: [u32; SIZE]) -> (u32, [u32; SIZE], bool) {
        let non_zero: Vec<u32> = row.iter().filter(|&&v| v != 0).cloned().collect();
        let mut merged = Vec::new();
        let mut gained = 0u32;
        let mut i = 0;

        while i < non_zero.len() {
            if i + 1 < non_zero.len() && non_zero[i] == non_zero[i + 1] {
                let value = non_zero[i] * 2;
                merged.push(value);
                gained += value;
                i += 2;
            } else {
                merged.push(non_zero[i]);
                i += 1;
            }
        }

        let mut new_row = [0u32; SIZE];
        for (i, &v) in merged.iter().enumerate() {
            new_row[i] = v;
        }

        let changed = new_row != row;
        (gained, new_row, changed)
    }

    fn transpose(grid: &Grid) -> Grid {
        let mut result = [[0u32; SIZE]; SIZE];
        for r in 0..SIZE {
            for c in 0..SIZE {
                result[c][r] = grid[r][c];
            }
        }
        result
    }

    fn reverse_rows(grid: &Grid) -> Grid {
        let mut result = *grid;
        for row in result.iter_mut() {
            row.reverse();
        }
        result
    }

    /// Hareketi uygular. 'Left' temel operasyondur; diğer yönler
    /// transpose/reverse kombinasyonlarıyla 'Left' mantığına indirgenir.
    /// Bu yaklaşım, basit 90 derece matris rotasyonunun sütun sırasını
    /// ters çevirip yanlış sonuç üretebileceği bir tuzaktan kaçınır
    /// (bu hata Python versiyonunda bulunup düzeltilmiştir).
    fn make_move(&mut self, direction: Key) -> bool {
        let working = match direction {
            Key::Right => Self::reverse_rows(&self.grid),
            Key::Up => Self::transpose(&self.grid),
            Key::Down => Self::reverse_rows(&Self::transpose(&self.grid)),
            _ => self.grid, // Left
        };

        let mut any_changed = false;
        let mut new_working = [[0u32; SIZE]; SIZE];

        for (i, &row) in working.iter().enumerate() {
            let (gained, new_row, changed) = Self::compress_and_merge(row);
            self.score += gained;
            any_changed = any_changed || changed;
            new_working[i] = new_row;
        }

        self.grid = match direction {
            Key::Right => Self::reverse_rows(&new_working),
            Key::Up => Self::transpose(&new_working),
            Key::Down => Self::transpose(&Self::reverse_rows(&new_working)),
            _ => new_working,
        };

        if any_changed {
            self.spawn_tile();
            if self.score > self.best {
                self.best = self.score;
            }
            self.check_game_state();
        }

        any_changed
    }

    fn check_game_state(&mut self) {
        for row in self.grid.iter() {
            if row.contains(&2048) {
                self.won = true;
            }
        }

        if !self.empty_cells().is_empty() {
            return;
        }

        // Boş hücre yok; satır veya sütunlarda birleşme mümkün mü kontrol et
        for row in self.grid.iter() {
            let (_, _, changed) = Self::compress_and_merge(*row);
            if changed {
                return;
            }
        }
        let transposed = Self::transpose(&self.grid);
        for row in transposed.iter() {
            let (_, _, changed) = Self::compress_and_merge(*row);
            if changed {
                return;
            }
        }

        self.game_over = true;
    }
}

fn render(game: &Game) {
    let mut out = String::new();
    out.push_str("\x1b[H");
    out.push_str(&format!("Skor: {}    En İyi: {}\r\n\r\n", game.score, game.best));

    for row in game.grid.iter() {
        out.push_str("+------+------+------+------+\r\n");
        out.push('|');
        for &val in row.iter() {
            if val == 0 {
                out.push_str("      |");
            } else {
                out.push_str(&format!("{:^6}|", val));
            }
        }
        out.push_str("\r\n");
    }
    out.push_str("+------+------+------+------+\r\n");

    out.push_str("\r\nW/A/S/D veya ok tuşları: kaydır   R: yeniden başlat   Q: çıkış\r\n");

    if game.won {
        out.push_str("\r\n🎉 2048'e ulaştınız! Devam edebilirsiniz.\r\n");
    }
    if game.game_over {
        out.push_str("\r\n💀 OYUN BİTTİ — hamle kalmadı. R: yeniden başla, Q: çıkış\r\n");
    }

    print!("{}", out);
    io::stdout().flush().unwrap();
}

fn enable_raw_mode() {
    let _ = Command::new("stty").args(["-F", "/dev/tty", "raw", "-echo"]).status();
}

fn disable_raw_mode() {
    let _ = Command::new("stty").args(["-F", "/dev/tty", "sane"]).status();
}

/// Stdin'den bir tuş okur ve ortak Key enum'una çevirir. Ok tuşları
/// terminallerde ESC [ A/B/C/D şeklinde 3 byte'lık bir dizi olarak
/// gelir; bu fonksiyon bu diziyi tanıyıp WASD ile aynı anlama gelen
/// Key değerine çevirir.
fn read_key(stdin: &mut impl Read) -> Option<Key> {
    let mut buf = [0u8; 1];
    if stdin.read_exact(&mut buf).is_err() {
        return None;
    }

    if buf[0] == 27 {
        let mut seq = [0u8; 2];
        if stdin.read_exact(&mut seq).is_ok() && seq[0] == b'[' {
            return Some(match seq[1] {
                b'A' => Key::Up,
                b'B' => Key::Down,
                b'C' => Key::Right,
                b'D' => Key::Left,
                _ => Key::Unknown,
            });
        }
        return Some(Key::Unknown);
    }

    Some(match buf[0] as char {
        'w' | 'W' => Key::Up,
        's' | 'S' => Key::Down,
        'a' | 'A' => Key::Left,
        'd' | 'D' => Key::Right,
        'r' | 'R' => Key::Restart,
        'q' | 'Q' => Key::Quit,
        _ => Key::Unknown,
    })
}

fn current_time_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42)
}

fn main() {
    enable_raw_mode();
    print!("\x1b[2J");

    let mut game = Game::new(current_time_seed());
    render(&game);

    let mut stdin = io::stdin();

    loop {
        let key = match read_key(&mut stdin) {
            Some(k) => k,
            None => break,
        };

        match key {
            Key::Quit => break,
            Key::Restart => {
                game = Game::new(current_time_seed());
            }
            Key::Up | Key::Down | Key::Left | Key::Right => {
                if !game.game_over {
                    game.make_move(key);
                }
            }
            Key::Unknown => {}
        }

        render(&game);
    }

    print!("\x1b[2J\x1b[H");
    disable_raw_mode();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_game(grid: Grid) -> Game {
        Game { grid, score: 0, best: 0, won: false, game_over: false, rng_state: 1, spawn_disabled: true }
    }

    #[test]
    fn test_compress_merge_basic() {
        let (score, row, _) = Game::compress_and_merge([2, 2, 0, 0]);
        assert_eq!(row, [4, 0, 0, 0]);
        assert_eq!(score, 4);
    }

    #[test]
    fn test_compress_merge_no_chain() {
        // 2,2,2,2 -> 4,4,0,0 (zincir birleşme olmamalı)
        let (score, row, _) = Game::compress_and_merge([2, 2, 2, 2]);
        assert_eq!(row, [4, 4, 0, 0]);
        assert_eq!(score, 8);
    }

    #[test]
    fn test_compress_merge_gap() {
        let (score, row, _) = Game::compress_and_merge([2, 0, 2, 0]);
        assert_eq!(row, [4, 0, 0, 0]);
        assert_eq!(score, 4);
    }

    #[test]
    fn test_move_left() {
        let grid = [
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [4, 0, 0, 4],
        ];
        let (s, _, _) = Game::compress_and_merge(grid[0]);
        assert_eq!(s, 4); // 2+2=4
        let (s2, _, _) = Game::compress_and_merge(grid[3]);
        assert_eq!(s2, 8); // 4+4=8
    }

    #[test]
    fn test_move_up_direction_correct() {
        // KRİTİK TEST: Python versiyonunda bulunan bug'ı (rotasyon yön
        // hatası) burada da kontrol ediyoruz. Sütun [2,0,0,4] yukarı
        // kaydırılınca üstte [2,4,0,0] olmalı (sırasını korumalı).
        // spawn_disabled=true olduğundan rastgele tile eklenmesi
        // test sonucunu etkilemez.
        let mut grid: Grid = [[0u32; SIZE]; SIZE];
        grid[0][0] = 2;
        grid[3][0] = 4;
        let mut game = make_test_game(grid);

        game.make_move(Key::Up);

        let col0: Vec<u32> = (0..SIZE).map(|r| game.grid[r][0]).collect();
        assert_eq!(col0, vec![2, 4, 0, 0], "Yukarı kaydırma sütun sırasını korumalı");
    }

    #[test]
    fn test_move_down_direction_correct() {
        let mut grid: Grid = [[0u32; SIZE]; SIZE];
        grid[0][0] = 2;
        grid[3][0] = 4;
        let mut game = make_test_game(grid);

        game.make_move(Key::Down);

        let col0: Vec<u32> = (0..SIZE).map(|r| game.grid[r][0]).collect();
        assert_eq!(col0, vec![0, 0, 2, 4], "Aşağı kaydırma sütunu altta sıkıştırmalı, sırayı korumalı");
    }

    #[test]
    fn test_2048_win_condition() {
        let mut grid = [[0u32; SIZE]; SIZE];
        grid[0][0] = 2048;
        let mut game = make_test_game(grid);
        game.check_game_state();
        assert!(game.won);
    }

    #[test]
    fn test_game_over_when_stuck() {
        // Hiçbir birleşme mümkün olmayan dolu bir ızgara
        let grid = [
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ];
        let mut game = make_test_game(grid);
        game.check_game_state();
        assert!(game.game_over);
    }

    #[test]
    fn test_not_game_over_with_empty_cell() {
        let mut grid = [[2u32; SIZE]; SIZE];
        grid[0][0] = 0; // bir boş hücre var
        let mut game = make_test_game(grid);
        game.check_game_state();
        assert!(!game.game_over);
    }
}
