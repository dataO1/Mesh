/// This algorithm computes the pitch track of a mono audio signal using
/// probabilistic Yin algorithm.
///
/// - The input mono audio signal is preprocessed with a FrameCutter to segment into
/// frameSize chunks with a overlap hopSize.
/// - The pitch frequencies, probabilities and RMS values of the chunks are then
/// calculated by PitchYinProbabilities algorithm. The results of all chunks are
/// aggregated into a Essentia pool.
/// - The pitch frequencies and probabilities are finally sent to
/// PitchYinProbabilitiesHMM algorithm to get a smoothed pitch track and a voiced
/// probability.
///
/// References:
///   [1] M. Mauch and S. Dixon, "pYIN: A Fundamental Frequency Estimator
///   Using Probabilistic Threshold Distributions," in Proceedings of the
///   IEEE International Conference on Acoustics, Speech, and Signal Processing
///   (ICASSP 2014)Project Report, 2004
#[allow(dead_code)]
pub struct PitchYinProbabilistic<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchYinProbabilistic<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the pitch is computed
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `outputUnvoiced` parameter.
    ///
    /// whether output unvoiced frame, zero: output non-voiced pitch as 0.; abs: output
    /// non-voiced pitch as absolute values; negative: output non-voiced pitch as
    /// negative values
    pub fn output_unvoiced(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("outputUnvoiced", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size of FFT
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `lowRMSThreshold` parameter.
    ///
    /// the low RMS amplitude threshold
    pub fn low_rms_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowRMSThreshold", value)?;
        Ok(self)
    }
    /// Sets the `preciseTime` parameter.
    ///
    /// use non-standard precise YIN timing (slow).
    pub fn precise_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("preciseTime", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchYinProbabilistic<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchYinProbabilistic {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchYinProbabilistic<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input mono audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchYinProbabilisticResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(PitchYinProbabilisticResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchYinProbabilistic<'a, crate::Initialized> {
    type Output = PitchYinProbabilistic<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchYinProbabilistic")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchYinProbabilisticResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchYinProbabilisticResult<'algorithm, 'result> {
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// the output pitch estimations
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
    /// Get the `voicedProbabilities` output from the computation result.
    ///
    /// # Description
    ///
    /// the voiced probabilities
    pub fn voiced_probabilities(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("voicedProbabilities")?)
    }
}
