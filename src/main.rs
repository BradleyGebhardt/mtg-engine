mod card;
mod db;
mod gui;
mod query;

use db::db::fetch_cards_filtered;

use std::error::Error;

use clap::Parser;

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, glib, Button, Calendar, Grid};
use gtk4 as gtk;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    query: Option<String>,
    #[arg(long)]
    json: bool,
    #[arg(long)]
    gui: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    if args.gui {
        let app = Application::builder()
            .application_id("org.mtg-engine")
            .build();

        app.connect_activate(|app| {
            // We create the main window.
            let window = ApplicationWindow::builder()
                .application(app)
                .default_width(640)
                .default_height(480)
                .title("mtg-engine")
                .build();

            let main_grid = Grid::builder()
                .row_spacing(16)
                .column_spacing(16)
                .build();

            let button = Button::with_label("Click me!");
            button.connect_clicked(|_| {
                eprintln!("Clicked!");
            });
            main_grid.attach(&button, 0, 0, 1, 1);

            let calendar = Calendar::new();
            main_grid.attach(&calendar, 0, 1, 1, 3);

            window.set_child(Some(&main_grid));

            // Show the window.
            window.present();
        });

        app.run_with_args::<&str>(&[]);

        return Ok(());
    }

    let cards = fetch_cards_filtered(args.query.clone())?;

    if args.json {
        println!("{}", serde_json::to_string(&cards)?);
    } else {
        for card in cards {
            println!("{card}\n");
        }
    }

    Ok(())
}
