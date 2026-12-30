/// This algorithm estimates the tempo in bpm and beat positions given an audio
/// signal. The algorithm combines several periodicity functions and estimates beats
/// using TempoTap and TempoTapTicks. It combines:
/// - onset detection functions based on high-frequency content (see OnsetDetection)
/// - complex-domain spectral difference function (see OnsetDetection)
/// - periodicity function based on energy bands (see FrequencyBands,
/// TempoScaleBands)
///
/// Note that this algorithm is outdated in terms of beat tracking accuracy, and it
/// is highly recommended to use RhythmExtractor2013 instead.
///
/// Quality: outdated (use RhythmExtractor2013 instead).
///
/// An exception is thrown if neither "useOnset" nor "useBands" are enabled (i.e.
/// set to true).
#[allow(dead_code)]
pub struct RhythmExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> RhythmExtractor<'a, crate::Initialized> {
    /// Sets the `tempoHints` parameter.
    ///
    /// the optional list of initial beat locations, to favor the detection of pre-
    /// determined tempo period and beats alignment [s]
    pub fn tempo_hints(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tempoHints", value)?;
        Ok(self)
    }
    /// Sets the `lastBeatInterval` parameter.
    ///
    /// the minimum interval between last beat and end of file [s]
    pub fn last_beat_interval(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lastBeatInterval", value)?;
        Ok(self)
    }
    /// Sets the `maxTempo` parameter.
    ///
    /// the fastest tempo to detect [bpm]
    pub fn max_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxTempo", value)?;
        Ok(self)
    }
    /// Sets the `useOnset` parameter.
    ///
    /// whether or not to use onsets as periodicity function
    pub fn use_onset(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useOnset", value)?;
        Ok(self)
    }
    /// Sets the `numberFrames` parameter.
    ///
    /// the number of feature frames to buffer on
    pub fn number_frames(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberFrames", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the number audio samples used to compute a feature
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the number of audio samples per features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `frameHop` parameter.
    ///
    /// the number of feature frames separating two evaluations
    pub fn frame_hop(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameHop", value)?;
        Ok(self)
    }
    /// Sets the `minTempo` parameter.
    ///
    /// the slowest tempo to detect [bpm]
    pub fn min_tempo(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minTempo", value)?;
        Ok(self)
    }
    /// Sets the `tolerance` parameter.
    ///
    /// the minimum interval between two consecutive beats [s]
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `useBands` parameter.
    ///
    /// whether or not to use band energy as periodicity function
    pub fn use_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useBands", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        RhythmExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(RhythmExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> RhythmExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<RhythmExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(RhythmExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for RhythmExtractor<'a, crate::Initialized> {
    type Output = RhythmExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RhythmExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RhythmExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RhythmExtractorResult<'algorithm, 'result> {
    /// Get the `estimates` output from the computation result.
    ///
    /// # Description
    ///
    /// the bpm estimation per frame [bpm]
    pub fn estimates(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("estimates")?)
    }
    /// Get the `bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// the tempo estimation [bpm]
    pub fn bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm")?)
    }
    /// Get the `bpmIntervals` output from the computation result.
    ///
    /// # Description
    ///
    /// list of beats interval [s]
    pub fn bpm_intervals(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpmIntervals")?)
    }
    /// Get the `ticks` output from the computation result.
    ///
    /// # Description
    ///
    ///  the estimated tick locations [s]
    pub fn ticks(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ticks")?)
    }
}
