//! End-to-end tour of the `tricktaking` crate.
//!
//! Run it with:
//!
//! ```sh
//! cargo run --example showcase
//! ```
//!
//! It walks the three layers the crate is built from, in order:
//!
//! 1. **The shared core** — follow-suit and trump-aware trick resolution
//!    ([`must_follow`], [`trick_winner`]), which are identical across every
//!    trick-taking game.
//! 2. **Per-game rulesets** — [`bridge`] and [`spades`] as thin [`TrickTaking`]
//!    impls. Each only says what trump a contract implies, adds any extra
//!    legality, and scores a finished hand.
//! 3. **The generic engine** — [`engine::TrickPlay`] lifts any `TrickTaking`
//!    game into the card-agnostic [`engine::GameRules`] trait so the
//!    [`engine::run`] driver can play a whole hand without ever mentioning
//!    cards, and [`engine::GameRules::view_for`] projects the hidden-information
//!    view each seat is entitled to.

use tricktaking::bridge::{Bridge, Contract, Strain};
use tricktaking::card::{Card, Rank, Suit};
use tricktaking::engine::{run, GameRules, TrickPlay, TrickState};
use tricktaking::spades::{Bid, Spades};
use tricktaking::{must_follow, trick_winner, PlayState, PlayedCard, Seat, Trick, TrickTaking, Trump};

/// A fresh 52-card deck, suit-major then rank-ascending (Two .. Ace).
fn standard_deck() -> Vec<Card> {
    let mut deck = Vec::with_capacity(52);
    for &suit in &Suit::ALL {
        for &rank in &Rank::ALL {
            deck.push(Card::new(rank, suit));
        }
    }
    deck
}

/// Split a deck into `seats` equal hands by slicing — deterministic, so the
/// example prints the same hand every run (no RNG dependency).
fn deal(deck: &[Card], seats: usize) -> Vec<Vec<Card>> {
    let per = deck.len() / seats;
    (0..seats)
        .map(|seat| deck[seat * per..(seat + 1) * per].to_vec())
        .collect()
}

/// Build a `Trick` from `(seat, card)` plays in play order, leader first.
fn trick(plays: &[(Seat, Card)]) -> Trick {
    let mut t = Trick::new(plays[0].0);
    for &(seat, card) in plays {
        t.plays.push(PlayedCard { seat, card });
    }
    t
}

fn cards(cs: &[Card]) -> String {
    cs.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    section("1. The shared core: follow-suit and trick resolution");
    core_rules();

    section("2a. Bridge as a TrickTaking impl");
    bridge_scoring();

    section("2b. Spades as a TrickTaking impl");
    spades_constraints();

    section("3. The generic engine: play a whole spades hand through `run`");
    full_hand_through_engine();
}

/// `must_follow` and `trick_winner` are the rules every trick-taking game
/// shares, so they live in the crate root and take no game at all.
fn core_rules() {
    use Rank::{Ace, Five, King, Queen, Ten, Three, Two};
    use Suit::{Hearts, Spades as S};

    // Follow-suit: holding the led suit, only those cards are legal.
    let hand = [
        Card::new(Two, Hearts),
        Card::new(King, Hearts),
        Card::new(Ace, S),
    ];
    println!("hand: {}", cards(&hand));
    println!(
        "  led ♥  -> legal: {}   (the off-suit A♠ is filtered out)",
        cards(&must_follow(&hand, Some(Hearts)))
    );
    println!(
        "  on lead -> legal: {}   (anything goes when you lead)",
        cards(&must_follow(&hand, None))
    );

    // No-trump: the highest card of the *led* suit wins; an off-suit can't.
    let no_trump = trick(&[
        (0, Card::new(King, Hearts)),
        (1, Card::new(Ace, Hearts)),
        (2, Card::new(Two, S)),
        (3, Card::new(Five, Hearts)),
    ]);
    println!(
        "\nled ♥, no-trump: {} -> seat {} wins with the A♥",
        cards(&no_trump.plays.iter().map(|p| p.card).collect::<Vec<_>>()),
        trick_winner(&no_trump, Trump::NoTrump)
    );

    // Same led suit, but now spades are trump: the lowly 2♠ ruffs the A♥.
    let ruffed = trick(&[
        (0, Card::new(King, Hearts)),
        (1, Card::new(Ace, Hearts)),
        (2, Card::new(Two, S)),
        (3, Card::new(Queen, Hearts)),
    ]);
    println!(
        "led ♥, ♠ trump:  {} -> seat {} wins: the 2♠ ruffs",
        cards(&ruffed.plays.iter().map(|p| p.card).collect::<Vec<_>>()),
        trick_winner(&ruffed, Trump::Suit(S))
    );

    // When several ruff, the highest trump takes it.
    let over_ruff = trick(&[
        (0, Card::new(Ace, Hearts)),
        (1, Card::new(Three, S)),
        (2, Card::new(Ten, S)),
        (3, Card::new(Queen, S)),
    ]);
    println!(
        "several ruff:    {} -> seat {} wins with the top trump",
        cards(&over_ruff.plays.iter().map(|p| p.card).collect::<Vec<_>>()),
        trick_winner(&over_ruff, Trump::Suit(S))
    );
}

/// Bridge plugs into the core by saying what trump a `Contract`'s strain
/// implies and scoring the declaring side (positive made, negative set).
fn bridge_scoring() {
    let game = Bridge;
    let contracts = [
        ("4♠ non-vul, making 10", Strain::Spades, 4, false, [6, 2, 4, 1]),
        ("3NT non-vul, making 9", Strain::NoTrump, 3, false, [5, 2, 4, 2]),
        ("4♥ non-vul, down one", Strain::Hearts, 4, false, [5, 2, 4, 2]),
    ];
    for (label, strain, level, vulnerable, tricks) in contracts {
        let contract = Contract {
            level,
            strain,
            declarer: 0,
            vulnerable,
        };
        println!(
            "{label:<24} -> declaring side scores {:>5}",
            game.score(&contract, &tricks)
        );
    }
}

/// Spades plugs in differently: trump is always spades, leading spades is
/// illegal until they're "broken", and scoring is per partnership with nil.
fn spades_constraints() {
    let game = Spades;

    // You can't *lead* a spade until one has been played — unless that's all
    // you hold. Here seat 0 still has a heart, and no trick has completed.
    let hands = vec![
        vec![Card::new(Rank::Two, Suit::Spades), Card::new(Rank::King, Suit::Hearts)],
        vec![],
        vec![],
        vec![],
    ];
    let st = PlayState::new(Trump::Suit(Suit::Spades), hands, 0);
    let on_lead = true;
    println!(
        "lead 2♠ before spades are broken? {}",
        game.can_play(&st, 0, Card::new(Rank::Two, Suit::Spades), on_lead)
    );
    println!(
        "lead K♥ instead?                  {}",
        game.can_play(&st, 0, Card::new(Rank::King, Suit::Hearts), on_lead)
    );

    // Scoring is [team {0,2}, team {1,3}]. Seat 0 bids and makes nil.
    let bids = [
        Bid { tricks: 0 }, // seat 0: nil
        Bid { tricks: 4 },
        Bid { tricks: 3 }, // seat 2: partner of the nil bidder
        Bid { tricks: 4 },
    ];
    let tricks_won = [0, 4, 3, 6];
    println!(
        "\nbids {:?}, tricks {:?}",
        bids.map(|b| b.tricks),
        tricks_won
    );
    println!(
        "  score [team{{0,2}}, team{{1,3}}] = {:?}   (+100 nil bonus, +30 for the made 3-bid)",
        game.score(&bids, &tricks_won)
    );
}

/// The payoff: a complete spades hand driven by the *generic* `run` driver.
/// `run` only sequences turns and picks the first legal action — every
/// trick-taking rule lives behind the `TrickPlay` adapter.
fn full_hand_through_engine() {
    let game = Spades;
    let bids = [
        Bid { tricks: 3 },
        Bid { tricks: 3 },
        Bid { tricks: 3 },
        Bid { tricks: 4 },
    ];
    let hands = deal(&standard_deck(), 4);
    let trump = game.trump(&bids);

    let rules = TrickPlay {
        game,
        contract: bids,
    };
    let state = TrickState {
        play: PlayState::new(trump, hands, 0),
    };

    // The hidden-information projection: seat 0 sees its own cards and only the
    // *sizes* of every hand — never an opponent's actual cards. This is the
    // seam a mental-poker layer would realize cryptographically.
    let view = rules.view_for(&state, 0);
    println!("seat 0's hand:        {}", cards(&view.my_hand));
    println!("hand sizes it sees:   {:?}", view.opponent_hand_sizes);
    println!("opponents' cards:     hidden\n");

    // Play the entire hand. `run` never mentions a card.
    let final_state = run(&rules, state).expect("every seat always has a legal play");

    println!("tricks played:        {}", final_state.play.completed.len());
    println!("tricks won by seat:   {:?}", final_state.play.tricks_won);

    // `outcome` is `None` until the hand is over; now it yields the score.
    match rules.outcome(&final_state) {
        Some(score) => println!("final score [t{{0,2}}, t{{1,3}}]: {score:?}"),
        None => println!("hand not finished"),
    }
}

fn section(title: &str) {
    println!("\n=== {title} ===");
}
