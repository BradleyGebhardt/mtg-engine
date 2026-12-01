mod card;
mod db;
mod query;
mod gui;

use db::db::fetch_cards_filtered;

use std::error::Error;

use clap::Parser;

use open_gpui::{App, Context, Entity, Render, Window, div, prelude::*, rgb};
use open_gpui_platform::application;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    query: Option<String>,
    #[arg(long)]
    json: bool,
    #[arg(long)]
    gui: bool,
}

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(format!("Count: {}", self.count))
            .child(
                div()
                    .id("Increment")
                    .px_3()
                    .py_1()
                    .bg(rgb(0x3b82f6))
                    .hover(|style| style.bg(rgb(0x2563eb)))
                    .rounded_md()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    }))
                    .child("Add"),
            )
    }
}

struct Hello {
    counter: Entity<Counter>,
}

impl Hello {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            counter: cx.new(|_| Counter { count: 0 }),
        }
    }
}

impl Render for Hello {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xffffff))
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .child("Hello from Open GPUI")
            .child(self.counter.clone())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let cards = fetch_cards_filtered(args.query)?;

    if args.gui {
        application().run(|cx: &mut App| {
            cx.open_window(Default::default(), |_, cx| cx.new(Hello::new))
                .expect("failed to open window");
        });
    } else if args.json {
        println!("{}", serde_json::to_string(&cards)?);
    } else {
        for card in cards {
            println!("{card}\n");
        }
    }

    Ok(())
}
