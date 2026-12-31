//! Claude Code and git: here or not, and what to type if not.

use dibs_runner::ready::{Claude, Git};
use egui::{Color32, Frame, Margin, RichText, Ui};

use super::{theme, widgets};
use crate::app::{Action, Setup};

const GET_CLAUDE: &str =
    if cfg!(windows) { "irm https://claude.ai/install.ps1 | iex" } else { "curl -fsSL https://claude.ai/install.sh | bash" };
const GET_GIT: &str = if cfg!(windows) { "winget install --id Git.Git -e" } else { "sudo apt install git" };
const NAME: &str = "git config --global user.name \"Your Name\"";
const MAIL: &str = "git config --global user.email \"you@example.com\"";

pub fn show(ui: &mut Ui, setup: &Setup, actions: &mut Vec<Action>) {
    let Some(found) = &setup.found else {
        ui.label(widgets::faint("Checking Claude Code and git..."));
        return;
    };
    let shell = if cfg!(windows) { "PowerShell" } else { "a terminal" };
    match &found.claude {
        Claude::Ready(v) => row(ui, "Claude Code", "Ready", theme::GREEN, &format!("Version {v}, signed in."), &[]),
        Claude::Missing => {
            row(ui, "Claude Code", "Missing", theme::RED, &format!("dibs runs on Claude Code, with your own Claude account. Install it in {shell}, then run claude once to sign in."), &[GET_CLAUDE]);
        }
        Claude::TooOld(v) => row(ui, "Claude Code", "Too old", theme::RED, &format!("You have {v}. Update it in {shell}."), &["claude update"]),
        Claude::SignedOut => row(ui, "Claude Code", "Signed out", theme::RED, &format!("Sign in with your own Claude account, in {shell}."), &["claude auth login"]),
    }
    match &found.git {
        Git::Ready(v) => row(ui, "Git", "Ready", theme::GREEN, &format!("Version {v}."), &[]),
        Git::Missing => row(ui, "Git", "Missing", theme::AMBER, "You can do without, but then nothing can be undone and only one worker builds at a time.", &[GET_GIT]),
        Git::NoName => row(ui, "Git", "Needs your name", theme::AMBER, "Git won't save work until it knows a name to put on it. Any will do.", &[NAME, MAIL]),
    }
    if !found.all_good() {
        ui.horizontal(|ui| {
            if setup.is_looking() {
                ui.label(widgets::faint("Checking..."));
            } else if widgets::primary(ui, "Check again", theme::GREEN).clicked() {
                actions.push(Action::CheckAgain);
            }
        });
    }
}

fn row(ui: &mut Ui, name: &str, state: &str, color: Color32, more: &str, commands: &[&str]) {
    Frame::new().fill(theme::TILE).corner_radius(10).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).font(theme::bold(15.0)));
            widgets::tag(ui, state, color);
        });
        ui.label(widgets::faint(more));
        for c in commands {
            ui.horizontal(|ui| {
                if ui.button("Copy").on_hover_text(*c).clicked() {
                    ui.ctx().copy_text((*c).into());
                }
                ui.label(RichText::new(*c).monospace().color(theme::TEXT));
            });
        }
    });
}
