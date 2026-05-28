use bigdecimal::{BigDecimal, FromPrimitive as _, Zero, One};
use diesel::Connection;
use log::{debug, warn};
use poise::CreateReply;
use poise::serenity_prelude::{
    ButtonStyle, ComponentInteractionCollector, CreateActionRow, CreateButton,
    CreateInteractionResponseFollowup,
};
use std::time::Duration;

use crate::prelude::*;

pub struct BlackjackGame {
    pub deck: Deck,
    pub player_hand: Vec<Card>,
    pub dealer_hand: Vec<Card>,
    pub is_player_turn: bool,
}

impl Default for BlackjackGame {
    fn default() -> Self {
        Self::new()
    }
}

impl BlackjackGame {
    pub fn new() -> Self {
        let mut deck = Deck::new();
        deck.shuffle();
        let mut player_hand = Vec::new();
        let mut dealer_hand = Vec::new();

        // Deal initial cards: player, dealer, player, dealer
        if let Some(card) = deck.draw() {
            player_hand.push(card);
        }
        if let Some(card) = deck.draw() {
            dealer_hand.push(card);
        }
        if let Some(card) = deck.draw() {
            player_hand.push(card);
        }
        if let Some(card) = deck.draw() {
            dealer_hand.push(card);
        }

        Self {
            deck,
            player_hand,
            dealer_hand,
            is_player_turn: true,
        }
    }

    /// Calculate the value of a hand.
    /// Aces count as 11 unless that would cause the total to exceed 21, in which case they count as 1.
    pub fn calculate_hand_value(hand: &[Card]) -> u8 {
        let mut total = 0;
        let mut aces = 0;
        for card in hand {
            match card.rank {
                Rank::Two => total += 2,
                Rank::Three => total += 3,
                Rank::Four => total += 4,
                Rank::Five => total += 5,
                Rank::Six => total += 6,
                Rank::Seven => total += 7,
                Rank::Eight => total += 8,
                Rank::Nine => total += 9,
                Rank::Ten | Rank::Jack | Rank::Queen | Rank::King => total += 10,
                Rank::Ace => {
                    total += 11;
                    aces += 1;
                }
            }
        }
        while total > 21 && aces > 0 {
            total -= 10;
            aces -= 1;
        }
        total
    }

    pub fn player_value(&self) -> u8 {
        Self::calculate_hand_value(&self.player_hand)
    }

    pub fn dealer_value(&self) -> u8 {
        Self::calculate_hand_value(&self.dealer_hand)
    }

    pub fn is_player_busted(&self) -> bool {
        self.player_value() > 21
    }

    pub fn is_dealer_busted(&self) -> bool {
        self.dealer_value() > 21
    }

    pub fn is_player_blackjack(&self) -> bool {
        self.player_hand.len() == 2 && self.player_value() == 21
    }

    pub fn is_dealer_blackjack(&self) -> bool {
        self.dealer_hand.len() == 2 && self.dealer_value() == 21
    }

    pub fn hit_player(&mut self) -> Option<Card> {
        if let Some(card) = self.deck.draw() {
            self.player_hand.push(card);
            Some(card)
        } else {
            None
        }
    }

    pub fn hit_dealer(&mut self) -> Option<Card> {
        if let Some(card) = self.deck.draw() {
            self.dealer_hand.push(card);
            Some(card)
        } else {
            None
        }
    }
}

fn format_hand(hand: &[Card], reveal_hidden: bool) -> String {
    let mut cards_str = Vec::new();
    for (i, card) in hand.iter().enumerate() {
        if i == 1 && !reveal_hidden {
            cards_str.push(format!(
                "`[??]` <:card_back:{}>",
                crate::knob::playing_card_emoji::EMOJI_CARD_BACKSIDE
            ));
        } else {
            cards_str.push(format!("`[{}]` <:card:{}>", card.text(), card.emoji_id()));
        }
    }
    cards_str.join(" ")
}

fn format_game_state(
    player_name: &str,
    player_hand: &[Card],
    dealer_hand: &[Card],
    reveal_hidden: bool,
    status_msg: &str,
) -> String {
    let dealer_val = if reveal_hidden {
        BlackjackGame::calculate_hand_value(dealer_hand)
    } else {
        BlackjackGame::calculate_hand_value(&dealer_hand[..1])
    };

    let player_val = BlackjackGame::calculate_hand_value(player_hand);

    let dealer_hand_str = format_hand(dealer_hand, reveal_hidden);
    let player_hand_str = format_hand(player_hand, true);

    format!(
        "### 🃏 Blackjack\n\n\
        **Dealer's Hand** (Total: {dealer_val})\n\
        {dealer_hand_str}\n\n\
        **{player_name}'s Hand** (Total: {player_val})\n\
        {player_hand_str}\n\n\
        {status_msg}"
    )
}

fn get_buttons(ctx_id: u64, can_double: bool) -> Vec<CreateActionRow> {
    let mut buttons = vec![
        CreateButton::new(format!("{}_hit", ctx_id))
            .label("Hit")
            .style(ButtonStyle::Primary),
        CreateButton::new(format!("{}_stand", ctx_id))
            .label("Stand")
            .style(ButtonStyle::Secondary),
    ];
    if can_double {
        buttons.push(
            CreateButton::new(format!("{}_double", ctx_id))
                .label("Double Down")
                .style(ButtonStyle::Success),
        );
    }
    vec![CreateActionRow::Buttons(buttons)]
}

/// Play Blackjack! Double your money or lose it all.
#[allow(clippy::too_many_lines)]
#[poise::command(
    slash_command,
    guild_only,
    user_cooldown = 5,
    check = guards::in_doints_category,
    check = guards::member_enrolled_in_doints,
    check = guards::in_casino
)]
pub async fn blackjack(
    ctx: PoiseContext<'_>,
    #[description = "How much are you betting? You can bet a maximum of 1,000.00"]
    #[max = 1000]
    bet: f64,
) -> Result<(), BotError> {
    // Turn float bet into BigDecimal
    let Some(bet) = BigDecimal::from_f64(bet) else {
        return Err(BotError::BigDecimalCast);
    };

    debug!(
        "User [{}] is playing blackjack, they bet {bet}",
        ctx.author().id.get()
    );

    // Get database pool and connection
    let pool = ctx.data().db_pool.clone();
    let mut conn = pool.get()?;

    // Fetch user
    let Some(better) = Users::get_doint_user(ctx.author().id, &mut conn)? else {
        warn!("User not in DB!");
        let _ = ctx
            .say("Uhh, you're not in the doint DB properly, tell doc.")
            .await?;
        return Ok(());
    };

    // Determine final bet amount
    let final_bet_amount = if better.bal < bet {
        better.bal.clone()
    } else {
        bet.clone()
    };

    if final_bet_amount <= BigDecimal::zero() {
        let _ = ctx.say("Bet something, will ya?!").await?;
        return Ok(());
    }

    // Ensure the bank can pay out the maximum win (up to 2 * bet in profit)
    let max_payout = &final_bet_amount * BigDecimal::from(2);
    if BankInterface::get_bank_balance(&mut conn)? < max_payout {
        let _ = ctx
            .say("The bank doesn't have enough money for that bet, sorry.")
            .await?;
        return Ok(());
    }

    // Deduct the initial bet from the player upfront
    conn.transaction::<(), BotError, _>(|conn| {
        let transfer = DointTransfer::new(
            DointTransferParty::DointUser(ctx.author().id.get()),
            DointTransferParty::Bank,
            final_bet_amount.clone(),
            false,
            DointTransferReason::CasinoLoss,
        )?;
        BankInterface::bank_transfer(conn, transfer)?;
        Ok(())
    })?;

    // Create the game state
    let mut game = BlackjackGame::new();

    // Check for immediate blackjack conditions
    let initial_result = if game.is_player_blackjack() && game.is_dealer_blackjack() {
        Some((BigDecimal::one(), "Both player and dealer have Blackjack! Push."))
    } else if game.is_player_blackjack() {
        let payout = BigDecimal::from_f64(2.5).expect("2.5 fits in BigDecimal");
        Some((payout, "Blackjack! You win 3:2!"))
    } else if game.is_dealer_blackjack() {
        Some((BigDecimal::zero(), "Dealer has Blackjack! You lost."))
    } else {
        None
    };

    if let Some((payout_mult, status_msg)) = initial_result {
        // Resolve immediately
        let final_payout = &final_bet_amount * &payout_mult;
        if final_payout > BigDecimal::zero() {
            conn.transaction::<(), BotError, _>(|conn| {
                let transfer = DointTransfer::new(
                    DointTransferParty::Bank,
                    DointTransferParty::DointUser(ctx.author().id.get()),
                    final_payout.clone(),
                    false,
                    DointTransferReason::CasinoWin,
                )?;
                BankInterface::bank_transfer(conn, transfer)?;
                Ok(())
            })?;
        }
        let state_str = format_game_state(
            ctx.author().name.as_str(),
            &game.player_hand,
            &game.dealer_hand,
            true,
            status_msg,
        );
        let _ = ctx.say(state_str).await?;
        return Ok(());
    }

    // Otherwise, play the game
    let state_str = format_game_state(
        ctx.author().name.as_str(),
        &game.player_hand,
        &game.dealer_hand,
        false,
        "Your turn.",
    );
    let handle = ctx.say(state_str).await?;

    // Determine if player has enough balance to double down
    // They need another final_bet_amount since we already took the first one
    let can_double = better.bal >= (&final_bet_amount * BigDecimal::from(2));
    let mut active_bet_amount = final_bet_amount.clone();
    let ctx_id = ctx.id();

    loop {
        let buttons = get_buttons(ctx_id, can_double && game.player_hand.len() == 2);
        handle
            .edit(ctx, CreateReply::default().components(buttons))
            .await?;

        // Wait for player response (30 seconds)
        let interaction = ComponentInteractionCollector::new(ctx.serenity_context())
            .timeout(Duration::from_secs(30))
            .filter(move |mci| mci.data.custom_id.starts_with(&format!("{}_", ctx_id)))
            .await;

        let Some(mci) = interaction else {
            // Timeout - Stand automatically
            game.is_player_turn = false;
            break;
        };

        mci.defer(ctx).await?;

        if mci.user.id != ctx.author().id {
            mci.create_followup(
                ctx,
                CreateInteractionResponseFollowup::new()
                    .ephemeral(true)
                    .content("This is not your game!"),
            )
            .await?;
            continue;
        }

        let custom_id = mci.data.custom_id.as_str();
        if custom_id.ends_with("_hit") {
            game.hit_player();
            if game.is_player_busted() {
                game.is_player_turn = false;
                break;
            }
            let state_str = format_game_state(
                ctx.author().name.as_str(),
                &game.player_hand,
                &game.dealer_hand,
                false,
                "Your turn.",
            );
            handle
                .edit(ctx, CreateReply::default().content(state_str))
                .await?;
        } else if custom_id.ends_with("_stand") {
            game.is_player_turn = false;
            break;
        } else if custom_id.ends_with("_double") {
            // Double down bet deduction
            conn.transaction::<(), BotError, _>(|conn| {
                let transfer = DointTransfer::new(
                    DointTransferParty::DointUser(ctx.author().id.get()),
                    DointTransferParty::Bank,
                    final_bet_amount.clone(),
                    false,
                    DointTransferReason::CasinoLoss,
                )?;
                BankInterface::bank_transfer(conn, transfer)?;
                Ok(())
            })?;
            active_bet_amount = &final_bet_amount * BigDecimal::from(2);
            game.hit_player();
            game.is_player_turn = false;
            break;
        }
    }

    // Remove buttons
    handle
        .edit(ctx, CreateReply::default().components(vec![]))
        .await?;

    let status_msg = if game.is_player_busted() {
        "Bust! You went over 21 and lost."
    } else {
        // Dealer's Turn
        let state_str = format_game_state(
            ctx.author().name.as_str(),
            &game.player_hand,
            &game.dealer_hand,
            true,
            "Dealer is playing...",
        );
        handle
            .edit(ctx, CreateReply::default().content(state_str))
            .await?;
        std::thread::sleep(Duration::from_secs(1));

        while game.dealer_value() < 17 {
            game.hit_dealer();
            let state_str = format_game_state(
                ctx.author().name.as_str(),
                &game.player_hand,
                &game.dealer_hand,
                true,
                "Dealer hits...",
            );
            handle
                .edit(ctx, CreateReply::default().content(state_str))
                .await?;
            std::thread::sleep(Duration::from_secs(1));
        }

        let player_val = game.player_value();
        let dealer_val = game.dealer_value();

        if game.is_dealer_busted() {
            let payout = &active_bet_amount * BigDecimal::from(2);
            conn.transaction::<(), BotError, _>(|conn| {
                let transfer = DointTransfer::new(
                    DointTransferParty::Bank,
                    DointTransferParty::DointUser(ctx.author().id.get()),
                    payout.clone(),
                    false,
                    DointTransferReason::CasinoWin,
                )?;
                BankInterface::bank_transfer(conn, transfer)?;
                Ok(())
            })?;
            "Dealer bust! You won!"
        } else if player_val > dealer_val {
            let payout = &active_bet_amount * BigDecimal::from(2);
            conn.transaction::<(), BotError, _>(|conn| {
                let transfer = DointTransfer::new(
                    DointTransferParty::Bank,
                    DointTransferParty::DointUser(ctx.author().id.get()),
                    payout.clone(),
                    false,
                    DointTransferReason::CasinoWin,
                )?;
                BankInterface::bank_transfer(conn, transfer)?;
                Ok(())
            })?;
            "You won!"
        } else if player_val < dealer_val {
            "Dealer won. Better luck next time!"
        } else {
            conn.transaction::<(), BotError, _>(|conn| {
                let transfer = DointTransfer::new(
                    DointTransferParty::Bank,
                    DointTransferParty::DointUser(ctx.author().id.get()),
                    active_bet_amount.clone(),
                    false,
                    DointTransferReason::CasinoWin,
                )?;
                BankInterface::bank_transfer(conn, transfer)?;
                Ok(())
            })?;
            "It's a push (tie)."
        }
    };

    // Final display update
    let state_str = format_game_state(
        ctx.author().name.as_str(),
        &game.player_hand,
        &game.dealer_hand,
        true,
        status_msg,
    );
    handle
        .edit(ctx, CreateReply::default().content(state_str))
        .await?;

    Ok(())
}
