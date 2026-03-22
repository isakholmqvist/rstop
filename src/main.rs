use std::{io::{self}, process::{Command, Stdio}, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer, layout::Rect, style::Stylize, symbols::border::{self}, text::{Line, Text}, widgets::{Block, Clear, Paragraph, Widget}, DefaultTerminal, Frame
};

fn main() -> Result<(), io::Error> {
    ratatui::run(|terminal| App::default().run(terminal))
}

#[derive(Debug, Default)]
pub struct App {
exit: bool
}

impl App {

/// runs the application's main loop until the user quits
pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
    while !self.exit {
        terminal.draw(|frame| self.draw(frame))?;
        self.handle_events()?;
    }
    Ok(())
}

fn draw(&self, frame: &mut Frame) {
    let duration = Duration::new(1, 0);
        frame.render_widget(Clear, frame.area());
        frame.render_widget(self, frame.area());
}

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event);
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
       match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {}
        } 
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ").bold();

        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);

        let binding = Command::new("ps")
            .args(["-d", "--sort=-%cpu", "--format=%cpu,pmem,fname"])
            .stdout(Stdio::piped())
            .spawn()
            .expect("No!");

        //binding.arg("-d");
        //binding.arg("--sort=-%cpu");
        //binding.arg("--format=%cpu,pmem,fname");

        let ps_out = binding.stdout.expect("wow");

        let head = Command::new("head")
            .arg("--lines=10")
            .stdin(Stdio::from(ps_out))
            .stdout(Stdio::piped())
            .spawn()
            .expect("woohoo");

        let output = head.wait_with_output().expect("Never got it");

        let st = String::from_utf8(output.stdout).unwrap();

        let counter_text = Text::from(vec![Line::from(vec![
            "Processes: ".into(),
            st.yellow()
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block.clone())
            .render(area, buf);

    }
}
