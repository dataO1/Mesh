/// This algorithm computes the spectrum energy of beats in an audio signal given
/// their positions. The energy is computed both on the whole frequency range and
/// for each of the specified frequency bands. See the SingleBeatLoudness algorithm
/// for a more detailed explanation.
///
/// Note that the algorithm will output empty results in the case if no beats are
/// specified in the "beats" parameter.
#[allow(dead_code)]
pub struct BeatsLoudness<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BeatsLoudness<'a, crate::Initialized> {
    /// Sets the `beatDuration` parameter.
    ///
    /// the duration of the window in which the beat will be restricted [s]
    pub fn beat_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beatDuration", value)?;
        Ok(self)
    }
    /// Sets the `frequencyBands` parameter.
    ///
    /// the list of bands to compute energy ratios [Hz
    pub fn frequency_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frequencyBands", value)?;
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
    /// Sets the `beats` parameter.
    ///
    /// the list of beat positions (each position is in seconds)
    pub fn beats(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beats", value)?;
        Ok(self)
    }
    /// Sets the `beatWindowDuration` parameter.
    ///
    /// the duration of the window in which to look for the beginning of the beat
    /// (centered around the positions in 'beats') [s]
    pub fn beat_window_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("beatWindowDuration", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        BeatsLoudness<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(BeatsLoudness {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BeatsLoudness<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BeatsLoudnessResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(BeatsLoudnessResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for BeatsLoudness<'a, crate::Initialized> {
    type Output = BeatsLoudness<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BeatsLoudness")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BeatsLoudnessResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BeatsLoudnessResult<'algorithm, 'result> {
    /// Get the `loudnessBandRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// the ratio of the beat's energy on each frequency band
    pub fn loudness_band_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudnessBandRatio")?)
    }
    /// Get the `loudness` output from the computation result.
    ///
    /// # Description
    ///
    /// the beat's energy in the whole spectrum
    pub fn loudness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("loudness")?)
    }
}
