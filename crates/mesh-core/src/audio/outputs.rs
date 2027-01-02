//! Which outputs master and cue play on

use super::backend::StereoPair;

/// Names the main output of a device whose user has not chosen one, by the
/// start of its name. Set by the start script of the Orange Pi.
const DEFAULT_MASTER_VAR: &str = "MESH_MAIN_OUTPUT";

/// An output the user chose
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputId {
    /// `StereoPair::left`
    Name(String),
    /// Place in the list of outputs, from configurations before 0.9.14
    Position(usize),
}

/// The outputs the user chose, None = not chosen
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutputChoice {
    pub master: Option<OutputId>,
    pub cue: Option<OutputId>,
}

/// The outputs there are, and the ones in use
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outputs {
    pub pairs: Vec<StereoPair>,
    /// Place in `pairs`
    pub master: usize,
    /// Place in `pairs`
    pub cue: usize,
    /// Names of the chosen outputs that are not there
    pub missing_master: Option<String>,
    pub missing_cue: Option<String>,
}

impl Outputs {
    /// The outputs that are there now, and which ones the choice leads to
    pub fn find(choice: &OutputChoice) -> Self {
        Self::resolve(super::get_available_stereo_pairs(), choice)
    }

    pub(super) fn resolve(pairs: Vec<StereoPair>, choice: &OutputChoice) -> Self {
        let default_master = std::env::var(DEFAULT_MASTER_VAR).ok().filter(|name| !name.is_empty());
        Self::resolve_with(pairs, choice, default_master.as_deref())
    }

    fn resolve_with(pairs: Vec<StereoPair>, choice: &OutputChoice, default_master: Option<&str>) -> Self {
        let place = |id: &Option<OutputId>| match id {
            Some(OutputId::Name(name)) => pairs.iter().position(|p| p.left == *name),
            Some(OutputId::Position(at)) => Some(*at).filter(|&at| at < pairs.len()),
            None => None,
        };
        let missing = |id: &Option<OutputId>| match id {
            Some(OutputId::Name(name)) if place(id).is_none() => {
                Some(name.split(":playback_").next().unwrap_or(name).to_string())
            }
            _ => None,
        };
        // Without JACK, both play on the system's default device, the first one
        let ports = pairs.first().is_some_and(|p| p.left != p.right);

        let master = place(&choice.master)
            .or_else(|| default_master.and_then(|name| pairs.iter().position(|p| p.left.starts_with(name))))
            .unwrap_or(0);
        let missing_cue = missing(&choice.cue);
        let cue = place(&choice.cue).unwrap_or_else(|| match (ports, &missing_cue) {
            (false, _) => 0,
            // The headphones must not end up on the speakers
            (true, Some(_)) => (0..pairs.len()).find(|&at| at != master).unwrap_or(0),
            (true, None) => usize::from(pairs.len() > 1),
        });
        Self { missing_master: missing(&choice.master), missing_cue, master, cue, pairs }
    }

    /// If the headphones have an output of their own
    pub fn separate(&self) -> bool {
        self.master != self.cue
    }

    /// Tells the user which chosen output is not there
    pub fn notice(&self) -> Option<String> {
        let line = |what: &str, missing: &Option<String>, at: usize| {
            let missing = missing.as_ref()?;
            let used = self.pairs.get(at).map_or("nothing", |p| p.label.as_str());
            Some(format!("{what} output {missing} not found, using {used}"))
        };
        let lines: Vec<String> = [
            line("Master", &self.missing_master, self.master),
            line("Cue", &self.missing_cue, self.cue),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!lines.is_empty()).then(|| lines.join(". "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DP: &str = "Built-in Audio Stereo:playback_FL";
    const FOSI: &str = "Fosi Audio DS2 Analog Stereo:playback_FL";
    const PHONES: &str = "Headphone (ES8388):playback_FL";

    fn pairs(names: &[&str]) -> Vec<StereoPair> {
        names
            .iter()
            .map(|n| StereoPair { label: n.to_string(), left: n.to_string(), right: n.replace("_FL", "_FR") })
            .collect()
    }

    fn named(master: &str, cue: &str) -> OutputChoice {
        OutputChoice { master: Some(OutputId::Name(master.into())), cue: Some(OutputId::Name(cue.into())) }
    }

    fn used(names: &[&str], choice: &OutputChoice, default_master: Option<&str>) -> (String, String) {
        let o = Outputs::resolve_with(pairs(names), choice, default_master);
        (o.pairs[o.master].left.clone(), o.pairs[o.cue].left.clone())
    }

    #[test]
    fn a_name_finds_its_output_wherever_it_is_in_the_list() {
        for list in [&[DP, FOSI, PHONES][..], &[FOSI, PHONES], &[PHONES, DP, FOSI]] {
            assert_eq!(used(list, &named(FOSI, PHONES), None), (FOSI.into(), PHONES.into()));
        }
    }

    #[test]
    fn old_positions_still_work() {
        let choice = OutputChoice { master: Some(OutputId::Position(1)), cue: Some(OutputId::Position(2)) };
        assert_eq!(used(&[DP, FOSI, PHONES], &choice, Some("Headphone")), (FOSI.into(), PHONES.into()));
    }

    #[test]
    fn without_a_choice_the_default_is_used() {
        let none = OutputChoice::default();
        assert_eq!(used(&[DP, FOSI, PHONES], &none, None), (DP.into(), FOSI.into()));
        assert_eq!(used(&[DP, FOSI, PHONES], &none, Some("Headphone")), (PHONES.into(), FOSI.into()));
        assert_eq!(used(&[DP], &none, Some("Headphone")), (DP.into(), DP.into()));
    }

    #[test]
    fn a_missing_output_is_replaced_and_named() {
        let o = Outputs::resolve_with(pairs(&[DP, PHONES]), &named(FOSI, PHONES), Some("Headphone"));
        assert_eq!((o.master, o.cue, o.separate()), (1, 1, false));
        assert!(o.notice().unwrap().starts_with("Master output Fosi Audio DS2 Analog Stereo not found"));

        // The cue does not move onto the speakers
        let o = Outputs::resolve_with(pairs(&[DP, FOSI]), &named(FOSI, PHONES), None);
        assert_eq!((o.master, o.cue), (1, 0));

        let nothing = Outputs::resolve_with(vec![], &named(FOSI, PHONES), None);
        assert!(nothing.notice().unwrap().ends_with("using nothing"));
        assert_eq!(Outputs::resolve_with(pairs(&[FOSI, PHONES]), &named(FOSI, PHONES), None).notice(), None);
    }

    #[test]
    fn without_ports_the_default_device_plays_both() {
        let devices: Vec<StereoPair> = ["[WASAPI] Speakers", "[WASAPI] Headset"]
            .iter()
            .map(|n| StereoPair { label: n.to_string(), left: n.to_string(), right: n.to_string() })
            .collect();
        let o = Outputs::resolve_with(devices.clone(), &OutputChoice::default(), None);
        assert_eq!((o.master, o.cue), (0, 0));
        let o = Outputs::resolve_with(devices, &named("[WASAPI] Speakers", "[WASAPI] Headset"), None);
        assert_eq!((o.master, o.cue), (0, 1));
    }
}
