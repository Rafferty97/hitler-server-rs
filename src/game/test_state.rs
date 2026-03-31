use super::*;
use serde::{Deserialize, Serialize};

/// Represents different test scenarios for quickly setting up game states
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum TestState {
    /// Start of night round - players need to confirm readiness
    NightRound,
    /// President's turn to nominate a chancellor
    PresidentNomination,
    /// Chancellor nominated, players voting
    Voting,
    /// President's turn to discard a card from 3 cards
    PresidentDiscard,
    /// Chancellor's turn to discard a card from 2 cards
    ChancellorDiscard,
    /// Chancellor requesting veto (veto power unlocked)
    VetoRequested,
    /// Veto approved by president
    VetoApproved,
    /// Card reveal phase - showing enacted policy
    CardReveal,
    /// Investigate player executive action
    InvestigatePlayer,
    /// Policy peek executive action
    PolicyPeek,
    /// Special election executive action
    SpecialElection,
    /// Execution executive action
    Execution,
    /// Monarchist prompt for special election hijack
    MonarchistPrompt,
    /// Monarchist election - dual chancellor selection
    MonarchistElection,
    /// Communist session start (bugging)
    CommunistBugging,
    /// Communist session start (radicalisation)
    CommunistRadicalisation,
    /// Communist session start (five year plan)
    CommunistFiveYearPlan,
    /// Communist session start (congress)
    CommunistCongress,
    /// Communist session start (confession)
    CommunistConfession,
    /// Congress state - communist learning allies
    Congress,
    /// Anarchist assassination phase
    Assassination,
    /// Game over - liberal victory
    GameOverLiberal,
    /// Game over - fascist victory
    GameOverFascist,
    /// Game over - communist victory
    GameOverCommunist,
    /// Game over - Hitler chancellor victory
    GameOverHitlerChancellor,
    /// Game over - Hitler executed victory
    GameOverHitlerExecuted,
    /// Game over - Capitalist executed victory
    GameOverCapitalistExecuted,
}

impl Game {
    /// Sets the game to a specific test state for frontend testing purposes
    pub fn set_test_state(&mut self, test_state: TestState) {
        use TestState::*;

        // Ensure we have at least some basic setup
        let num_players = self.num_players();
        let president = 0;
        let chancellor = 1;

        match test_state {
            NightRound => {
                self.state = GameState::Night {
                    confirmations: Confirmations::new(num_players),
                };
            }

            PresidentNomination => {
                self.state = GameState::Election {
                    president,
                    chancellor: None,
                    eligible_chancellors: self.eligble_chancellors(president),
                    votes: Votes::new(self.num_players_alive()),
                };
            }

            Voting => {
                self.state = GameState::Election {
                    president,
                    chancellor: Some(chancellor),
                    eligible_chancellors: self.eligble_chancellors(president),
                    votes: Votes::new(self.num_players_alive()),
                };
            }

            PresidentDiscard => {
                self.state = GameState::LegislativeSession {
                    president,
                    chancellor,
                    turn: LegislativeSessionTurn::President {
                        cards: [Party::Liberal, Party::Fascist, Party::Liberal],
                    },
                };
                self.last_government = Some(Government { president, chancellor });
            }

            ChancellorDiscard => {
                self.state = GameState::LegislativeSession {
                    president,
                    chancellor,
                    turn: LegislativeSessionTurn::Chancellor {
                        cards: [Party::Liberal, Party::Fascist],
                        veto: VetoStatus::CannotVeto,
                    },
                };
                self.last_government = Some(Government { president, chancellor });
            }

            VetoRequested => {
                // Enable veto power by setting fascist cards to 5
                self.board.fascist_cards = 5;
                self.state = GameState::LegislativeSession {
                    president,
                    chancellor,
                    turn: LegislativeSessionTurn::VetoRequested { cards: [Party::Fascist, Party::Fascist] },
                };
                self.last_government = Some(Government { president, chancellor });
            }

            VetoApproved => {
                self.board.fascist_cards = 5;
                self.state = GameState::LegislativeSession {
                    president,
                    chancellor,
                    turn: LegislativeSessionTurn::VetoApproved,
                };
                self.last_government = Some(Government { president, chancellor });
            }

            CardReveal => {
                self.state = GameState::CardReveal {
                    result: Party::Liberal,
                    chaos: false,
                    confirmations: Confirmations::new(self.num_players_alive()),
                    board_ready: false,
                };
            }

            InvestigatePlayer => {
                self.state = GameState::ChoosePlayer {
                    action: ExecutiveAction::InvestigatePlayer,
                    can_select: EligiblePlayers::only_one(president),
                    can_be_selected: self.eligible_players().not_investigated().exclude(president).make(),
                };
                self.last_government = Some(Government { president, chancellor });
            }

            PolicyPeek => {
                self.state = GameState::ActionReveal {
                    action: ExecutiveAction::PolicyPeak,
                    chosen_player: None,
                    confirmations: Confirmations::new(self.num_players_alive()),
                };
                self.last_government = Some(Government { president, chancellor });
            }

            SpecialElection => {
                self.state = GameState::ChoosePlayer {
                    action: ExecutiveAction::SpecialElection,
                    can_select: EligiblePlayers::only_one(president),
                    can_be_selected: self.eligible_players().exclude(president).make(),
                };
                self.last_government = Some(Government { president, chancellor });
            }

            Execution => {
                self.state = GameState::ChoosePlayer {
                    action: ExecutiveAction::Execution,
                    can_select: EligiblePlayers::only_one(president),
                    can_be_selected: self.eligible_players().exclude(president).make(),
                };
                self.last_government = Some(Government { president, chancellor });
            }

            MonarchistPrompt => {
                // Find or create a monarchist
                let monarchist = self
                    .players
                    .iter()
                    .position(|p| p.role == Role::Monarchist)
                    .unwrap_or(2); // Use player 2 if no monarchist exists
                self.state = GameState::PromptMonarchist {
                    monarchist,
                    last_president: president,
                    hijacked: false,
                };
            }

            MonarchistElection => {
                let monarchist = self
                    .players
                    .iter()
                    .position(|p| p.role == Role::Monarchist)
                    .unwrap_or(2);
                self.state = GameState::MonarchistElection {
                    monarchist,
                    last_president: president,
                    monarchist_chancellor: None,
                    president_chancellor: None,
                    eligible_chancellors: self.eligble_chancellors(monarchist),
                    votes: MonarchistVotes::new(self.num_players_alive(), monarchist),
                };
            }

            CommunistBugging => {
                self.state = GameState::CommunistStart { action: ExecutiveAction::Bugging };
                self.last_government = Some(Government { president, chancellor });
            }

            CommunistRadicalisation => {
                self.state = GameState::CommunistStart { action: ExecutiveAction::Radicalisation };
                self.last_government = Some(Government { president, chancellor });
            }

            CommunistFiveYearPlan => {
                self.state = GameState::ActionReveal {
                    action: ExecutiveAction::FiveYearPlan,
                    chosen_player: None,
                    confirmations: Confirmations::new(self.num_players_alive()),
                };
                self.last_government = Some(Government { president, chancellor });
            }

            CommunistCongress => {
                self.state = GameState::CommunistStart { action: ExecutiveAction::Congress };
                self.last_government = Some(Government { president, chancellor });
            }

            CommunistConfession => {
                self.state = GameState::ChoosePlayer {
                    action: ExecutiveAction::Confession,
                    can_select: EligiblePlayers::only_one(chancellor),
                    can_be_selected: EligiblePlayers::only(&[president, chancellor]),
                };
                self.last_government = Some(Government { president, chancellor });
            }

            Congress => {
                self.state = GameState::Congress;
            }

            Assassination => {
                let anarchist = self.players.iter().position(|p| p.role == Role::Anarchist).unwrap_or(3); // Use player 3 if no anarchist exists
                self.state = GameState::Assassination { anarchist, chosen_player: None };
                self.assassination = AssassinationState::Activated { anarchist };
            }

            GameOverLiberal => {
                self.state = GameState::GameOver(WinCondition::LiberalPolicyTrack);
            }

            GameOverFascist => {
                self.state = GameState::GameOver(WinCondition::FascistPolicyTrack);
            }

            GameOverCommunist => {
                self.state = GameState::GameOver(WinCondition::CommunistPolicyTrack);
            }

            GameOverHitlerChancellor => {
                self.state = GameState::GameOver(WinCondition::HitlerChancellor);
            }

            GameOverHitlerExecuted => {
                self.state = GameState::GameOver(WinCondition::HitlerExecuted);
            }

            GameOverCapitalistExecuted => {
                self.state = GameState::GameOver(WinCondition::CapitalistExecuted);
            }
        }
    }
}
