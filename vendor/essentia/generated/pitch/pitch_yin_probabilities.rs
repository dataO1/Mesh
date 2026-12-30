/// This algorithm estimates the fundamental frequencies, their probabilities given
/// the frame of a monophonic music signal. It is a part of the implementation of
/// the probabilistic Yin algorithm [1].
///
/// An exception is thrown if an empty signal is provided.
///
/// References:
///   [1] M. Mauch and S. Dixon, "pYIN: A Fundamental Frequency Estimator
///   Using Probabilistic Threshold Distributions," in Proceedings of the
///   IEEE International Conference on Acoustics, Speech, and Signal Processing
///   (ICASSP 2014)Project Report, 2004
#[allow(dead_code)]
pub struct PitchYinProbabilities<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchYinProbabilities<'a, crate::Initialized> {
    /// Sets the `frameSize` parameter.
    ///
    /// number of samples in the input frame
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `lowAmp` parameter.
    ///
    /// the low RMS amplitude threshold
    pub fn low_amp(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lowAmp", value)?;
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
    /// sampling rate of the input audio [Hz]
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
        PitchYinProbabilities<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchYinProbabilities {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchYinProbabilities<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal frame
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchYinProbabilitiesResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(PitchYinProbabilitiesResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchYinProbabilities<'a, crate::Initialized> {
    type Output = PitchYinProbabilities<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchYinProbabilities")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchYinProbabilitiesResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchYinProbabilitiesResult<'algorithm, 'result> {
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// the output pitch candidate frequencies in cents
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
    /// Get the `probabilities` output from the computation result.
    ///
    /// # Description
    ///
    /// the output pitch candidate probabilities
    pub fn probabilities(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("probabilities")?)
    }
    /// Get the `RMS` output from the computation result.
    ///
    /// # Description
    ///
    /// the output RMS value
    pub fn rms(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("RMS")?)
    }
}
