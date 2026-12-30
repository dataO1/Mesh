/// This algorithm detects onsets given an audio signal using SuperFlux algorithm.
/// This implementation is based on the available reference implementation in
/// python [2]. The algorithm computes spectrum of the input signal, summarizes
/// it into triangular band energies, and computes a onset detection function
/// based on spectral flux tracking spectral trajectories with a maximum
/// filter (SuperFluxNovelty). The peaks of the function are then detected
/// (SuperFluxPeaks).
///
/// References:
///   [1] Böck, S. and Widmer, G., Maximum Filter Vibrato Suppression for Onset
///   Detection, Proceedings of the 16th International Conference on Digital
///   Audio Effects (DAFx-13), 2013
///   [2] https://github.com/CPJKU/SuperFlux
#[allow(dead_code)]
pub struct SuperFluxExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SuperFluxExtractor<'a, crate::Initialized> {
    /// Sets the `combine` parameter.
    ///
    /// time threshold for double onsets detections (ms)
    pub fn combine(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("combine", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing low-level features
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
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
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size for computing low-level features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `ratioThreshold` parameter.
    ///
    /// ratio threshold for peak picking with respect to novelty_signal/novelty_average
    /// rate, use 0 to disable it (for low-energy onsets)
    pub fn ratio_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("ratioThreshold", value)?;
        Ok(self)
    }
    /// Sets the `threshold` parameter.
    ///
    /// threshold for peak peaking with respect to the difference between novelty_signal
    /// and average_signal (for onsets in ambient noise)
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SuperFluxExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SuperFluxExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SuperFluxExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SuperFluxExtractorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(SuperFluxExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SuperFluxExtractor<'a, crate::Initialized> {
    type Output = SuperFluxExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SuperFluxExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SuperFluxExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SuperFluxExtractorResult<'algorithm, 'result> {
    /// Get the `onsets` output from the computation result.
    ///
    /// # Description
    ///
    /// the onsets times
    pub fn onsets(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("onsets")?)
    }
}
