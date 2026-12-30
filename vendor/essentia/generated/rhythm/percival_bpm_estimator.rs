/// This algorithm estimates the tempo in beats per minute (BPM) from an input
/// signal as described in [1].
///
/// References:
///   [1] Percival, G., & Tzanetakis, G. (2014). Streamlined tempo estimation based
/// on autocorrelation and cross-correlation with pulses.
///   IEEE/ACM Transactions on Audio, Speech, and Language Processing, 22(12), 1765–
/// 1776.
///
#[allow(dead_code)]
pub struct PercivalBpmEstimator<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PercivalBpmEstimator<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// hop size for the analysis of the input signal
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// frame size for the analysis of the input signal
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `frameSizeOSS` parameter.
    ///
    /// frame size for the analysis of the Onset Strength Signal
    pub fn frame_size_oss(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSizeOSS", value)?;
        Ok(self)
    }
    /// Sets the `hopSizeOSS` parameter.
    ///
    /// hop size for the analysis of the Onset Strength Signal
    pub fn hop_size_oss(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSizeOSS", value)?;
        Ok(self)
    }
    /// Sets the `maxBPM` parameter.
    ///
    /// maximum BPM to detect
    pub fn max_bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxBPM", value)?;
        Ok(self)
    }
    /// Sets the `minBPM` parameter.
    ///
    /// minimum BPM to detect
    pub fn min_bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minBPM", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PercivalBpmEstimator<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PercivalBpmEstimator {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PercivalBpmEstimator<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PercivalBpmEstimatorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(PercivalBpmEstimatorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PercivalBpmEstimator<'a, crate::Initialized> {
    type Output = PercivalBpmEstimator<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PercivalBpmEstimator")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PercivalBpmEstimatorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PercivalBpmEstimatorResult<'algorithm, 'result> {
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
}
