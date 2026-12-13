//! One frontend-facing handle over the machines BBKEmu can run.
//!
//! The A-series (`Emulator`) and the 7980 (`Bbk7980`) share a keyboard
//! vocabulary and a "run one frame, take one frame" shape, but nothing else.
//! Frontends address both through [`Machine`] so their display, input and
//! main-loop code stays model-neutral; anything A-series-only (cheats, flash
//! saves, audio) matches on [`Machine::emulator_mut`].

use crate::bbk7980::{self, Bbk7980};
use crate::emulator::Emulator;
use crate::input::BbkKey;
use crate::lcd::Frame;
use crate::model::{BbkModel, MODEL_7980};

/// The board behind a [`Machine`].
///
/// The emulator is boxed: it carries the whole 32 KiB RAM and 2 MiB flash
/// inline, and a machine is moved (into a frontend's global, across a match
/// arm) far more often than it is dereferenced.
enum Board {
    A(Box<Emulator>),
    B7980(Box<Bbk7980>),
}

/// A running machine of either family.
pub struct Machine {
    board: Board,
    /// Matrix position the 7980 is holding, so `key_up` releases the same
    /// contact the press selected.
    pressed_7980: Option<u8>,
}

impl Machine {
    /// An A-series machine of `model`.
    pub fn new_emulator(model: &'static BbkModel) -> Self {
        Self::from_emulator(Emulator::new(model))
    }

    /// Wrap an A-series emulator the caller has already configured (firmware,
    /// core options, game card).
    pub fn from_emulator(emulator: Emulator) -> Self {
        Self {
            board: Board::A(Box::new(emulator)),
            pressed_7980: None,
        }
    }

    /// A 7980 board booting `nor` with an optional `nand` image.
    pub fn new_7980(nor: &[u8], nand: Option<&[u8]>) -> Self {
        Self {
            board: Board::B7980(Box::new(Bbk7980::new(nor, nand))),
            pressed_7980: None,
        }
    }

    pub fn model(&self) -> &'static BbkModel {
        match &self.board {
            Board::A(emu) => emu.model(),
            Board::B7980(_) => &MODEL_7980,
        }
    }

    pub fn is_7980(&self) -> bool {
        matches!(self.board, Board::B7980(_))
    }

    pub fn emulator(&self) -> Option<&Emulator> {
        match &self.board {
            Board::A(emu) => Some(emu),
            Board::B7980(_) => None,
        }
    }

    pub fn emulator_mut(&mut self) -> Option<&mut Emulator> {
        match &mut self.board {
            Board::A(emu) => Some(emu),
            Board::B7980(_) => None,
        }
    }

    pub fn board_7980(&self) -> Option<&Bbk7980> {
        match &self.board {
            Board::A(_) => None,
            Board::B7980(board) => Some(board),
        }
    }

    pub fn board_7980_mut(&mut self) -> Option<&mut Bbk7980> {
        match &mut self.board {
            Board::A(_) => None,
            Board::B7980(board) => Some(board),
        }
    }

    /// Run one 60 Hz frame.
    pub fn run_frame(&mut self) {
        match &mut self.board {
            Board::A(emu) => emu.run_frame(),
            Board::B7980(board) => board.run_frame(),
        }
    }

    /// Clock cycles the board has executed since reset.
    pub fn cycles(&self) -> u64 {
        match &self.board {
            Board::A(emu) => emu.cpu.cycles(),
            Board::B7980(board) => board.cycles(),
        }
    }

    /// Frames the board has run since reset.
    pub fn frame_count(&self) -> u64 {
        match &self.board {
            Board::A(emu) => emu.frame_count(),
            Board::B7980(board) => board.frame_count(),
        }
    }

    /// Program counter, for diagnostics.
    pub fn pc(&self) -> u16 {
        match &self.board {
            Board::A(emu) => emu.cpu.pc(),
            Board::B7980(board) => board.pc(),
        }
    }

    /// Decode the panel as a model-neutral frame.
    pub fn frame(&mut self) -> Frame {
        match &mut self.board {
            Board::A(emu) => {
                let pixels = emu.render_lcd_buffer();
                Frame::from_mono(&pixels, crate::lcd::LCD_WIDTH, crate::lcd::LCD_HEIGHT)
            }
            Board::B7980(board) => board.capture(),
        }
    }

    /// Device key code for a semantic key, used for skin press feedback.
    pub fn key_code(&self, key: BbkKey) -> Option<u8> {
        match &self.board {
            Board::A(_) => Some(key as u8),
            Board::B7980(_) => bbk7980::position(key),
        }
    }

    pub fn key_down(&mut self, key: BbkKey) {
        match &mut self.board {
            Board::A(emu) => emu.key_down(key),
            Board::B7980(board) => {
                if let Some(position) = bbk7980::position(key) {
                    let (row, column) = bbk7980::matrix(position);
                    board.key_down(row, column);
                    self.pressed_7980 = Some(position);
                }
            }
        }
    }

    pub fn key_up(&mut self) {
        match &mut self.board {
            Board::A(emu) => emu.key_up(),
            Board::B7980(board) => {
                if let Some(position) = self.pressed_7980.take() {
                    let (row, column) = bbk7980::matrix(position);
                    board.key_up(row, column);
                }
            }
        }
    }

    /// Press a device key code (a skin click on the 7980).
    pub fn key_down_code(&mut self, code: u8) {
        match &mut self.board {
            Board::A(emu) => {
                if let Some(key) = BbkKey::from_code(code) {
                    emu.key_down(key);
                }
            }
            Board::B7980(board) => {
                let (row, column) = bbk7980::matrix(code);
                board.key_down(row, column);
                self.pressed_7980 = Some(code);
            }
        }
    }

    /// Release a device key code.
    pub fn key_up_code(&mut self, code: u8) {
        match &mut self.board {
            Board::A(emu) => {
                let _ = code;
                emu.key_up();
            }
            Board::B7980(board) => {
                let (row, column) = bbk7980::matrix(code);
                board.key_up(row, column);
                if self.pressed_7980 == Some(code) {
                    self.pressed_7980 = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{MODEL_4980, MODEL_7980};

    #[test]
    fn the_machine_reports_the_model_it_runs() {
        let a = Machine::new_emulator(&MODEL_4980);
        assert_eq!(a.model().id, "4980");
        assert!(!a.is_7980());
        assert!(a.emulator().is_some());
        assert!(a.board_7980().is_none());

        let b = Machine::new_7980(&[0xFF; 64], None);
        assert_eq!(b.model().id, MODEL_7980.id);
        assert!(b.is_7980());
        assert!(b.emulator().is_none());
        assert!(b.board_7980().is_some());
    }

    #[test]
    fn a_held_7980_key_is_released_by_key_up() {
        let mut machine = Machine::new_7980(&[0xFF; 64], None);
        machine.key_down(BbkKey::Enter);
        let position = bbk7980::position(BbkKey::Enter).unwrap();
        let (row, column) = bbk7980::matrix(position);
        assert!(machine.board_7980().unwrap().memory().key(row, column));

        machine.key_up();
        assert!(!machine.board_7980().unwrap().memory().key(row, column));
    }

    #[test]
    fn keys_absent_from_the_7980_shell_are_ignored() {
        let mut machine = Machine::new_7980(&[0xFF; 64], None);
        assert_eq!(machine.key_code(BbkKey::Insert), None);
        machine.key_down(BbkKey::Insert);
        let memory = machine.board_7980().unwrap().memory();
        for position in 0..64 {
            let (row, column) = bbk7980::matrix(position);
            assert!(!memory.key(row, column), "contact {position} was pressed");
        }
    }
}
