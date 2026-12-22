//! Tests for creating games with a predetermined setup

use super::test_utils::advance_to_election;
use crate::error::GameError;
use crate::game::party::Party::{self, *};
use crate::game::player::{InvestigationResult, Role};
use crate::game::setup::GameSetup;
use crate::game::{Game, GameOptions, GameState, LegislativeSessionTurn};

fn create(num_players: usize, setup: &GameSetup) -> Result<Game, GameError> {
    let names: Vec<String> = (0..num_players).map(|i| format!("Player{}", i)).collect();
    Game::with_setup(GameOptions::default(), &names, setup)
}

fn assert_invalid(setup: GameSetup) {
    assert!(
        matches!(create(5, &setup), Err(GameError::InvalidGameSetup)),
        "{:?}",
        setup
    );
}

#[test]
fn test_same_setup_gives_same_game() {
    let snapshot = |seed| {
        let game = create(7, &GameSetup { seed, ..Default::default() }).unwrap();
        serde_json::to_string(&game).unwrap()
    };
    assert_eq!(snapshot(1), snapshot(1));
    assert_ne!(snapshot(1), snapshot(2));
}

#[test]
fn test_roles_are_assigned_in_joining_order() {
    let roles = vec![Role::Liberal, Role::Hitler, Role::Liberal, Role::Fascist, Role::Liberal];
    for seed in 0..20 {
        let setup = GameSetup {
            seed,
            roles: Some(roles.clone()),
            ..Default::default()
        };
        let game = create(5, &setup).unwrap();
        assert_eq!(game.players.iter().map(|p| p.role).collect::<Vec<_>>(), roles);

        // What each player knows must match the new roles, with nothing left over from the original deal
        for (i, player) in game.players.iter().enumerate() {
            for (j, known) in player.others.iter().enumerate() {
                let expected = match (i, j) {
                    (1, 3) => InvestigationResult::Role(Role::Fascist),
                    (3, 1) => InvestigationResult::Role(Role::Hitler),
                    _ => InvestigationResult::Unknown,
                };
                assert_eq!(*known, expected, "what player {} knows of {}", i, j);
            }
        }
    }
}

#[test]
fn test_first_president() {
    for president in 0..5 {
        let setup = GameSetup {
            first_president: Some(president),
            ..Default::default()
        };
        let mut game = create(5, &setup).unwrap();
        advance_to_election(&mut game);
        assert!(matches!(game.state, GameState::Election { president: p, .. } if p == president));
    }
}

#[test]
fn test_deck_is_drawn_in_order() {
    let deck = vec![Liberal, Fascist, Fascist, Liberal, Liberal];
    let setup = GameSetup { deck: deck.clone(), ..Default::default() };
    let mut game = create(5, &setup).unwrap();
    let mut drawn: Vec<Party> = (0..17).map(|_| game.deck.draw_one()).collect();
    assert_eq!(drawn[..5], deck);

    // It is still an ordinary deck, only rearranged
    drawn.retain(|card| *card == Liberal);
    assert_eq!(drawn.len(), 6);
    assert_eq!(game.deck.count(), 0);
}

#[test]
fn test_first_hand_comes_from_top_of_deck() {
    let setup = GameSetup {
        first_president: Some(0),
        deck: vec![Liberal, Fascist, Fascist],
        ..Default::default()
    };
    let mut game = create(5, &setup).unwrap();
    advance_to_election(&mut game);
    game.choose_player(0, 1).unwrap();
    for player in 0..5 {
        game.cast_vote(player, true).unwrap();
    }
    game.end_voting().unwrap();
    let GameState::LegislativeSession {
        turn: LegislativeSessionTurn::President { cards },
        ..
    } = game.state
    else {
        panic!("expected a legislative session");
    };
    // Hands are shown with the first card drawn on the right
    assert_eq!(cards, [Fascist, Fascist, Liberal]);
}

#[test]
fn test_impossible_setups_are_rejected() {
    use Role::{Fascist as F, Hitler as H, Liberal as L};
    for roles in [
        vec![],
        vec![H, F, L, L],
        vec![H, F, L, L, L, L],
        vec![H, H, L, L, L],
        vec![H, F, F, L, L],
    ] {
        assert_invalid(GameSetup { roles: Some(roles), ..Default::default() });
    }
    for deck in [vec![Liberal; 7], vec![Communist]] {
        assert_invalid(GameSetup { deck, ..Default::default() });
    }
    assert_invalid(GameSetup {
        first_president: Some(5),
        ..Default::default()
    });
}
