use std::io::{self, Write};
use std::sync::mpsc::{self, Sender};

use anyhow::Result;

pub enum LogEvent {
    Info(String),
    Warning(String),
    Confirm {
        prompt: String,
        response: Sender<bool>,
    },
    Done(Result<(), String>),
}

#[derive(Clone)]
pub enum Reporter {
    Console,
    Tui(Sender<LogEvent>),
}

impl Reporter {
    pub fn info(&self, message: impl Into<String>) {
        let message = message.into();
        match self {
            Self::Console => println!("{message}"),
            Self::Tui(sender) => {
                let _ = sender.send(LogEvent::Info(message));
            }
        }
    }

    pub fn warning(&self, message: impl Into<String>) {
        let message = message.into();
        match self {
            Self::Console => eprintln!("{message}"),
            Self::Tui(sender) => {
                let _ = sender.send(LogEvent::Warning(message));
            }
        }
    }

    pub fn confirm(&self, prompt: &str) -> Result<bool> {
        match self {
            Self::Console => {
                print!("{prompt}");
                io::stdout().flush()?;
                let mut answer = String::new();
                io::stdin().read_line(&mut answer)?;
                Ok(matches!(
                    answer.trim().to_ascii_lowercase().as_str(),
                    "y" | "yes"
                ))
            }
            Self::Tui(sender) => {
                let (response_tx, response_rx) = mpsc::channel();
                sender.send(LogEvent::Confirm {
                    prompt: prompt.to_owned(),
                    response: response_tx,
                })?;
                Ok(response_rx.recv()?)
            }
        }
    }
}
