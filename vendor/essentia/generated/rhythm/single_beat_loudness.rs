/// This algorithm computes the spectrum energy of a single beat across the whole
/// frequency range and on each specified frequency band given an audio segment.
/// It detects the onset of the beat within the input segment, computes spectrum
/// on a window starting on this onset, and estimates energy (see Energy and
/// EnergyBandRatio algorithms). The frequency bands used by default are: 0-200 Hz,
/// 200-400 Hz, 400-800 Hz, 800-1600 Hz, 1600-3200 Hz, 3200-22000Hz, following E.
/// Scheirer [1].
///
/// This algorithm throws an exception either when parameter beatDuration is larger
/// than beatWindowSize or when the size of the input beat segment is less than
/// beatWindowSize plus beatDuration.
///
/// References:
///   [1] E. D. Scheirer, "Tempo and beat analysis of acoustic musical signals,"
///   The Journal of the Acoustical Society of America, vol. 103, p. 588, 1998.
#[allow(dead_code)]
pub struct SingleBeatLoudness<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SingleBeatLoudness<'a, crate::Initialized> {
    /// Sets the `frequencyBands` parameter.
    ///
    /// frequency bands
    pub fn frequency_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frequencyBands", value)?;
        Ok(self)
    }
    /// Sets the `beatWindowDuration` parameter.
    ///
    /// window size for the beat's onset detection [s]
    pub fn beat_window_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beatWindowDuration", value)?;
        Ok(self)
    }
    /// Sets the `onsetStart` parameter.
    ///
    /// criteria for finding the start of the beat
    pub fn onset_start(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("onsetStart", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `beatDuration` parameter.
    ///
    /// window size for the beat's energy computation (the window starts at the onset)
    /// [s]
    pub fn beat_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beatDuration", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SingleBeatLoudness<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SingleBeatLoudness {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SingleBeatLoudness<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `beat`: audio segement containing a beat
    pub fn compute(
        &mut self,
        beat: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SingleBeatLoudnessResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("beat", beat)?;
        Ok(SingleBeatLoudnessResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SingleBeatLoudness<'a, crate::Initialized> {
    type Output = SingleBeatLoudness<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SingleBeatLoudness")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SingleBeatLoudnessResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SingleBeatLoudnessResult<'algorithm, 'result> {
    /// Get the `loudnessBandRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// the beat's energy ratio for each band
    pub fn loudness_band_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudnessBandRatio")?)
    }
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// the beat's energy across the whole spectrum
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
}
