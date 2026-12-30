/// Wrapper around Audio2Pitch and Pitch2Midi for real time application. This
/// algorithm has a state that is used to estimate note on/off events based on
/// consequent compute() calls.
#[allow(dead_code)]
pub struct Audio2Midi<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Audio2Midi<'a, crate::Initialized> {
    /// Sets the `maxFrequency` parameter.
    ///
    /// maximum frequency to detect in Hz
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `loudnessThreshold` parameter.
    ///
    /// loudness level above/below which note ON/OFF start to be considered, in decibels
    pub fn loudness_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("loudnessThreshold", value)?;
        Ok(self)
    }
    /// Sets the `applyTimeCompensation` parameter.
    ///
    /// whether to apply time compensation correction to MIDI note detection
    pub fn apply_time_compensation(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("applyTimeCompensation", value)?;
        Ok(self)
    }
    /// Sets the `midiBufferDuration` parameter.
    ///
    /// duration in seconds of buffer used for voting in MidiPool algorithm
    pub fn midi_buffer_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("midiBufferDuration", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// minimum frequency to detect in Hz
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minOffsetCheckPeriod` parameter.
    ///
    /// minimum time to wait until an offset is detected (testing only)
    pub fn min_offset_check_period(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minOffsetCheckPeriod", value)?;
        Ok(self)
    }
    /// Sets the `minOnsetCheckPeriod` parameter.
    ///
    /// minimum time to wait until an onset is detected (testing only)
    pub fn min_onset_check_period(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minOnsetCheckPeriod", value)?;
        Ok(self)
    }
    /// Sets the `minOccurrenceRate` parameter.
    ///
    /// rate of predominant pitch occurrence in MidiPool buffer to consider note ON
    /// event
    pub fn min_occurrence_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minOccurrenceRate", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// equivalent to I/O buffer size
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `pitchConfidenceThreshold` parameter.
    ///
    /// level of pitch confidence above which note ON/OFF start to be considered
    pub fn pitch_confidence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pitchConfidenceThreshold", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sample rate of incoming audio frames
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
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
    /// tuning frequency for semitone index calculation, corresponding to A3 [Hz]
    pub fn tuning_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuningFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minNoteChangePeriod` parameter.
    ///
    /// minimum time to wait until a note change is detected (testing only)
    pub fn min_note_change_period(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minNoteChangePeriod", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Audio2Midi<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Audio2Midi {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Audio2Midi<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame to analyse
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Audio2MidiResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(Audio2MidiResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Audio2Midi<'a, crate::Initialized> {
    type Output = Audio2Midi<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Audio2Midi")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct Audio2MidiResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> Audio2MidiResult<'algorithm, 'result> {
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// detected loudness in decibels
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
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
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// pitch given in Hz
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
}
