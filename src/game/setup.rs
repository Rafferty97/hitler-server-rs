use super::{party::Party, player::Role, Game, GameOptions};
use crate::error::GameError;
use serde::{Deserialize, Serialize};

/// Fixes the parts of a game that are normally left to chance, so that tests are repeatable.
///
/// Only games that could really have been dealt are allowed. Anything left out is decided by `seed`,
/// so two games with the same setup, players and actions are always identical.
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct GameSetup {
    /// Decides everything that isn't specified below, including later reshuffles.
    pub seed: u64,
    /// The role of each player, in the order that they joined.
    pub roles: Option<Vec<Role>>,
    /// The index of the first player to be nominated as president.
    pub first_president: Option<usize>,
    /// The first cards to be drawn, in order. The rest of the deck is shuffled beneath them.
    pub deck: Vec<Party>,
}

impl Game {
    /// Creates a new game with a predetermined setup.
    pub fn with_setup(opts: GameOptions, player_names: &[String], setup: &GameSetup) -> Result<Self, GameError> {
        let mut game = Game::new(opts, player_names, setup.seed)?;
        let num_players = game.num_players();

        if let Some(roles) = &setup.roles {
            // The roles must be a rearrangement of the ones that these options would deal
            let mut remaining = game.players.iter().map(|p| p.role).collect::<Vec<_>>();
            for role in roles {
                let idx = remaining.iter().position(|r| r == role);
                remaining.swap_remove(idx.ok_or(GameError::InvalidGameSetup)?);
            }
            if !remaining.is_empty() {
                return Err(GameError::InvalidGameSetup);
            }
            for (player, role) in game.players.iter_mut().zip(roles) {
                player.role = *role;
            }
            Self::reveal_roles(&mut game.players);
        }

        if let Some(president) = setup.first_president {
            game.check_player_index(president)
                .map_err(|_| GameError::InvalidGameSetup)?;
            // The presidency moves on by one when the first round starts
            game.presidential_turn = (president + num_players - 1) % num_players;
        }

        game.deck.stack(&setup.deck)?;
        Ok(game)
    }
}
