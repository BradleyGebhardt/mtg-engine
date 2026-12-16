use crate::db::db::fetch_cards_filtered;
use crate::card::card::Card;

use open_gpui::{Render, Window, div, prelude::*, rgb};

pub struct Root {
    query: Option<String>,
    cards: Vec<Card>,
}

impl Root {
    pub fn new(query: Option<String>) -> Self {

        let cards = match fetch_cards_filtered(query.clone()) {
            Ok(filtered_cards) => filtered_cards,
            Err(error) => todo!("Manage the filter error")
        };

        Self {
            query: query,
            cards,
        }
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .children(self.cards.iter().map(|card| {
                div()
                    .text_color(rgb(0xfff))
                    .child(card.name.clone())
            }))
    }
}
