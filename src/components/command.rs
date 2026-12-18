use async_trait::async_trait;
use serde::Deserialize;
use termion::style;
use thiserror::Error;

use crate::color::Color;
use crate::command::{BetterCommand, BetterCommandError};
use crate::component::Component;
use crate::config::global_config::GlobalConfig;
use crate::default_prepare;

#[derive(knus::Decode, Debug, Deserialize)]
pub struct Command {
    #[knus(property, default=Color::White)]
    color: Color,
    #[knus(argument)]
    command: String,
}

#[async_trait]
impl Component for Command {
    async fn print(self: Box<Self>, _global_config: &GlobalConfig, _width: Option<usize>) {
        self.print_or_error()
            .unwrap_or_else(|err| println!("Command error: {err}"));
        println!();
    }
    default_prepare!();
}

#[derive(Error, Debug)]
pub enum CommandError {
    #[error(transparent)]
    BetterCommandError(#[from] BetterCommandError),

    #[error(transparent)]
    IOError(#[from] std::io::Error),
}

impl Command {
    pub fn print_or_error(self) -> Result<(), CommandError> {
        // We probably don't have to handle command not found for sh
        let output = BetterCommand::new("sh")
            .arg("-c")
            .arg(&self.command)
            .check_status_and_get_output_string()?;

        println!(
            "{}{}{}",
            self.color.fg_str(),
            output.trim_end(),
            style::Reset
        );

        Ok(())
    }
}
