#[cfg(test)]
mod blackjack_tests {
    use crate::prelude::*;
    use crate::invocable::standard::casino::blackjack::BlackjackGame;

    #[test]
    fn test_card_text_and_emojis() {
        let card = Card::new(Suit::Spades, Rank::Ace);
        assert_eq!(card.text(), "A♠");
        assert!(card.emoji_id() > 0);

        let card2 = Card::new(Suit::Hearts, Rank::Ten);
        assert_eq!(card2.text(), "10♥");
        assert!(card2.emoji_id() > 0);
    }

    #[test]
    fn test_generic_cards() {
        // Verify we can create Card with custom suit and rank types
        let custom_card = Card::new("CustomSuit".to_string(), 42);
        assert_eq!(custom_card.suit, "CustomSuit");
        assert_eq!(custom_card.rank, 42);

        // Verify we can build a Deck with custom card types
        let mut custom_deck = Deck {
            cards: vec![custom_card.clone(), Card::new("Another".to_string(), 99)],
        };
        assert_eq!(custom_deck.cards.len(), 2);
        
        let drawn = custom_deck.draw().unwrap();
        assert_eq!(drawn.suit, "Another");
        assert_eq!(drawn.rank, 99);
    }

    #[test]
    fn test_deck_operations() {
        let mut deck = Deck::new();
        assert_eq!(deck.cards.len(), 52);

        let _c1 = deck.draw().unwrap();
        assert_eq!(deck.cards.len(), 51);

        // Shuffle deck
        let mut deck2 = Deck::new();
        deck2.shuffle();
        // Since it's shuffled, at least some of the cards should be in different positions compared to a new deck,
        // but to avoid rare test failures, we just assert length and that draw works.
        assert_eq!(deck2.cards.len(), 52);
        assert!(deck2.draw().is_some());
    }

    #[test]
    fn test_hand_value_calculations() {
        // 10 + 7 = 17
        let hand1 = vec![
            Card::new(Suit::Clubs, Rank::Ten),
            Card::new(Suit::Hearts, Rank::Seven),
        ];
        assert_eq!(BlackjackGame::calculate_hand_value(&hand1), 17);

        // Ace + Jack = 21 (Blackjack)
        let hand2 = vec![
            Card::new(Suit::Clubs, Rank::Ace),
            Card::new(Suit::Spades, Rank::Jack),
        ];
        assert_eq!(BlackjackGame::calculate_hand_value(&hand2), 21);

        // Ace + Ace = 12 (11 + 1)
        let hand3 = vec![
            Card::new(Suit::Clubs, Rank::Ace),
            Card::new(Suit::Diamonds, Rank::Ace),
        ];
        assert_eq!(BlackjackGame::calculate_hand_value(&hand3), 12);

        // Ace + Ace + Ace = 13 (11 + 1 + 1)
        let hand4 = vec![
            Card::new(Suit::Clubs, Rank::Ace),
            Card::new(Suit::Diamonds, Rank::Ace),
            Card::new(Suit::Spades, Rank::Ace),
        ];
        assert_eq!(BlackjackGame::calculate_hand_value(&hand4), 13);

        // Ace + Five + King = 16 (1 + 5 + 10)
        let hand5 = vec![
            Card::new(Suit::Clubs, Rank::Ace),
            Card::new(Suit::Diamonds, Rank::Five),
            Card::new(Suit::Spades, Rank::King),
        ];
        assert_eq!(BlackjackGame::calculate_hand_value(&hand5), 16);

        // 10 + 7 + 5 = 22 (Busted)
        let hand6 = vec![
            Card::new(Suit::Clubs, Rank::Ten),
            Card::new(Suit::Hearts, Rank::Seven),
            Card::new(Suit::Diamonds, Rank::Five),
        ];
        assert_eq!(BlackjackGame::calculate_hand_value(&hand6), 22);
    }

    #[test]
    fn test_blackjack_game_state() {
        let game = BlackjackGame::new();
        // Starts with 2 player cards, 2 dealer cards
        assert_eq!(game.player_hand.len(), 2);
        assert_eq!(game.dealer_hand.len(), 2);
        assert_eq!(game.deck.cards.len(), 48); // 52 - 4 = 48
        assert!(game.is_player_turn);

        // Test state methods
        let mut mock_game = BlackjackGame {
            deck: Deck::new(),
            player_hand: vec![
                Card::new(Suit::Clubs, Rank::Ten),
                Card::new(Suit::Hearts, Rank::Seven),
            ],
            dealer_hand: vec![
                Card::new(Suit::Diamonds, Rank::Ace),
                Card::new(Suit::Spades, Rank::King),
            ],
            is_player_turn: true,
        };

        assert_eq!(mock_game.player_value(), 17);
        assert_eq!(mock_game.dealer_value(), 21);
        assert!(!mock_game.is_player_busted());
        assert!(!mock_game.is_dealer_busted());
        assert!(!mock_game.is_player_blackjack());
        assert!(mock_game.is_dealer_blackjack()); // Ace + King = 21 (length 2)

        // Hit player
        mock_game.hit_player().unwrap();
        assert_eq!(mock_game.player_hand.len(), 3);

        // Check if busted logic works
        mock_game.player_hand.push(Card::new(Suit::Spades, Rank::Ten)); // total now >= 27
        assert!(mock_game.is_player_busted());
    }
}
