/// This algorithm estimates the midi note ON/OFF detection from raw pitch and
/// voiced values, using midi buffer and uncertainty checkers.
#[allow(dead_code)]
pub struct Pitch2Midi<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Pitch2Midi<'a, crate::Initialized> {
    /// Sets the `minOccurrenceRate` parameter.
    ///
    /// minimum number of times a midi note has to ocur compared to total capacity
    pub fn min_occurrence_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minOccurrenceRate", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// Audio sample rate
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `applyTimeCompensation` parameter.
    ///
    /// whether to apply time compensation in the timestamp of the note toggle messages.
    pub fn apply_time_compensation(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("applyTimeCompensation", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// minimum detectable frequency
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `transpositionAmount` parameter.
    ///
    /// Apply transposition (in semitones) to the detected MIDI notes.
    pub fn transposition_amount(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("transpositionAmount", value)?;
        Ok(self)
    }
    /// Sets the `tuningFrequency` parameter.
    ///
    /// reference tuning frequency in Hz
    pub fn tuning_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuningFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minOffsetCheckPeriod` parameter.
    ///
    /// minimum time to wait until an offset is detected (s)
    pub fn min_offset_check_period(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minOffsetCheckPeriod", value)?;
        Ok(self)
    }
    /// Sets the `minOnsetCheckPeriod` parameter.
    ///
    /// minimum time to wait until an onset is detected (s)
    pub fn min_onset_check_period(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minOnsetCheckPeriod", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// Pitch Detection analysis hop size in samples, equivalent to I/O buffer size
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `minNoteChangePeriod` parameter.
    ///
    /// minimum time to wait until a note change is detected (s)
    pub fn min_note_change_period(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minNoteChangePeriod", value)?;
        Ok(self)
    }
    /// Sets the `midiBufferDuration` parameter.
    ///
    /// duration in seconds of buffer used for voting in the note toggle detection
    /// algorithm
    pub fn midi_buffer_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("midiBufferDuration", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Pitch2Midi<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Pitch2Midi {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Pitch2Midi<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `voiced`: whether the frame is voiced or not, (0, 1)
    /// * `pitch`: pitch given in Hz for conversion
    pub fn compute(
        &mut self,
        voiced: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Pitch2MidiResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("voiced", voiced)?;
        self.algorithm.set_input("pitch", pitch)?;
        Ok(Pitch2MidiResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Pitch2Midi<'a, crate::Initialized> {
    type Output = Pitch2Midi<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Pitch2Midi")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct Pitch2MidiResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> Pitch2MidiResult<'algorithm, 'result> {
    /// Get the `messageType` output from the computation result.
    ///
    /// # Description
    ///
    /// the output of MIDI message type, as string, {noteoff, noteon, noteoff-noteon}
    pub fn message_type(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorString>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("messageType")?)
    }
    /// Get the `midiNoteNumber` output from the computation result.
    ///
    /// # Description
    ///
    /// the output of detected MIDI note number, as integer, in range [0,127]
    pub fn midi_note_number(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("midiNoteNumber")?)
    }
    /// Get the `timeCompensation` output from the computation result.
    ///
    /// # Description
    ///
    /// time to be compensated in the messages
    pub fn time_compensation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("timeCompensation")?)
    }
}
