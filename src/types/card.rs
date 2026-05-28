use rand::rng;
use rand::seq::SliceRandom as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

impl Suit {
    pub fn all() -> &'static [Suit] {
        &[Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs]
    }

    pub fn text(self) -> &'static str {
        match self {
            Suit::Spades => "♠",
            Suit::Hearts => "♥",
            Suit::Diamonds => "♦",
            Suit::Clubs => "♣",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Rank {
    pub fn all() -> &'static [Rank] {
        &[
            Rank::Two,
            Rank::Three,
            Rank::Four,
            Rank::Five,
            Rank::Six,
            Rank::Seven,
            Rank::Eight,
            Rank::Nine,
            Rank::Ten,
            Rank::Jack,
            Rank::Queen,
            Rank::King,
            Rank::Ace,
        ]
    }

    pub fn text(self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card<S = Suit, R = Rank> {
    pub suit: S,
    pub rank: R,
}

impl<S, R> Card<S, R> {
    pub fn new(suit: S, rank: R) -> Self {
        Self { suit, rank }
    }
}

impl Card<Suit, Rank> {
    pub fn text(self) -> String {
        format!("{}{}", self.rank.text(), self.suit.text())
    }

    /// Retrieve the emoji ID for this card if available in the custom emoji set.
    pub fn emoji_id(self) -> u64 {
        use crate::knob::playing_card_emoji::*;
        match (self.suit, self.rank) {
            (Suit::Diamonds, Rank::King) => EMOJI_CARD_DIAMONDS_KING,
            (Suit::Diamonds, Rank::Queen) => EMOJI_CARD_DIAMONDS_QUEEN,
            (Suit::Diamonds, Rank::Jack) => EMOJI_CARD_DIAMONDS_JACK,
            (Suit::Diamonds, Rank::Ten) => EMOJI_CARD_DIAMONDS_TEN,
            (Suit::Diamonds, Rank::Nine) => EMOJI_CARD_DIAMONDS_NINE,
            (Suit::Diamonds, Rank::Eight) => EMOJI_CARD_DIAMONDS_EIGHT,
            (Suit::Diamonds, Rank::Seven) => EMOJI_CARD_DIAMONDS_SEVEN,
            (Suit::Diamonds, Rank::Six) => EMOJI_CARD_DIAMONDS_SIX,
            (Suit::Diamonds, Rank::Five) => EMOJI_CARD_DIAMONDS_FIVE,
            (Suit::Diamonds, Rank::Four) => EMOJI_CARD_DIAMONDS_FOUR,
            (Suit::Diamonds, Rank::Three) => EMOJI_CARD_DIAMONDS_THREE,
            (Suit::Diamonds, Rank::Two) => EMOJI_CARD_DIAMONDS_TWO,
            (Suit::Diamonds, Rank::Ace) => EMOJI_CARD_DIAMONDS_ACE,

            (Suit::Hearts, Rank::King) => EMOJI_CARD_HEARTS_KING,
            (Suit::Hearts, Rank::Queen) => EMOJI_CARD_HEARTS_QUEEN,
            (Suit::Hearts, Rank::Jack) => EMOJI_CARD_HEARTS_JACK,
            (Suit::Hearts, Rank::Ten) => EMOJI_CARD_HEARTS_TEN,
            (Suit::Hearts, Rank::Nine) => EMOJI_CARD_HEARTS_NINE,
            (Suit::Hearts, Rank::Eight) => EMOJI_CARD_HEARTS_EIGHT,
            (Suit::Hearts, Rank::Seven) => EMOJI_CARD_HEARTS_SEVEN,
            (Suit::Hearts, Rank::Six) => EMOJI_CARD_HEARTS_SIX,
            (Suit::Hearts, Rank::Five) => EMOJI_CARD_HEARTS_FIVE,
            (Suit::Hearts, Rank::Four) => EMOJI_CARD_HEARTS_FOUR,
            (Suit::Hearts, Rank::Three) => EMOJI_CARD_HEARTS_THREE,
            (Suit::Hearts, Rank::Two) => EMOJI_CARD_HEARTS_TWO,
            (Suit::Hearts, Rank::Ace) => EMOJI_CARD_HEARTS_ACE,

            (Suit::Spades, Rank::King) => EMOJI_CARD_SPADES_KING,
            (Suit::Spades, Rank::Queen) => EMOJI_CARD_SPADES_QUEEN,
            (Suit::Spades, Rank::Jack) => EMOJI_CARD_SPADES_JACK,
            (Suit::Spades, Rank::Ten) => EMOJI_CARD_SPADES_TEN,
            (Suit::Spades, Rank::Nine) => EMOJI_CARD_SPADES_NINE,
            (Suit::Spades, Rank::Eight) => EMOJI_CARD_SPADES_EIGHT,
            (Suit::Spades, Rank::Seven) => EMOJI_CARD_SPADES_SEVEN,
            (Suit::Spades, Rank::Six) => EMOJI_CARD_SPADES_SIX,
            (Suit::Spades, Rank::Five) => EMOJI_CARD_SPADES_FIVE,
            (Suit::Spades, Rank::Four) => EMOJI_CARD_SPADES_FOUR,
            (Suit::Spades, Rank::Three) => EMOJI_CARD_SPADES_THREE,
            (Suit::Spades, Rank::Two) => EMOJI_CARD_SPADES_TWO,
            (Suit::Spades, Rank::Ace) => EMOJI_CARD_SPADES_ACE,

            (Suit::Clubs, Rank::King) => EMOJI_CARD_CLUBS_KING,
            (Suit::Clubs, Rank::Queen) => EMOJI_CARD_CLUBS_QUEEN,
            (Suit::Clubs, Rank::Jack) => EMOJI_CARD_CLUBS_JACK,
            (Suit::Clubs, Rank::Ten) => EMOJI_CARD_CLUBS_TEN,
            (Suit::Clubs, Rank::Nine) => EMOJI_CARD_CLUBS_NINE,
            (Suit::Clubs, Rank::Eight) => EMOJI_CARD_CLUBS_EIGHT,
            (Suit::Clubs, Rank::Seven) => EMOJI_CARD_CLUBS_SEVEN,
            (Suit::Clubs, Rank::Six) => EMOJI_CARD_CLUBS_SIX,
            (Suit::Clubs, Rank::Five) => EMOJI_CARD_CLUBS_FIVE,
            (Suit::Clubs, Rank::Four) => EMOJI_CARD_CLUBS_FOUR,
            (Suit::Clubs, Rank::Three) => EMOJI_CARD_CLUBS_THREE,
            (Suit::Clubs, Rank::Two) => EMOJI_CARD_CLUBS_TWO,
            (Suit::Clubs, Rank::Ace) => EMOJI_CARD_CLUBS_ACE,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Deck<S = Suit, R = Rank> {
    pub cards: Vec<Card<S, R>>,
}

impl Default for Deck<Suit, Rank> {
    fn default() -> Self {
        Self::new()
    }
}

impl Deck<Suit, Rank> {
    pub fn new() -> Self {
        let mut cards = Vec::with_capacity(52);
        for suit in Suit::all() {
            for rank in Rank::all() {
                cards.push(Card::new(*suit, *rank));
            }
        }
        Self { cards }
    }
}

impl<S, R> Deck<S, R> {
    pub fn shuffle(&mut self) {
        let mut rng = rng();
        self.cards.shuffle(&mut rng);
    }

    pub fn draw(&mut self) -> Option<Card<S, R>> {
        self.cards.pop()
    }
}
