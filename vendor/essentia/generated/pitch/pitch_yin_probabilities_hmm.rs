/// This algorithm estimates the smoothed fundamental frequency given the pitch
/// candidates and probabilities using hidden Markov models. It is a part of the
/// implementation of the probabilistic Yin algorithm [1].
///
/// An exception is thrown if an empty signal is provided.
///
/// References:
///   [1] M. Mauch and S. Dixon, "pYIN: A Fundamental Frequency Estimator
///   Using Probabilistic Threshold Distributions," in Proceedings of the
///   IEEE International Conference on Acoustics, Speech, and Signal Processing
///   (ICASSP 2014)Project Report, 2004
#[allow(dead_code)]
pub struct PitchYinProbabilitiesHmm<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchYinProbabilitiesHmm<'a, crate::Initialized> {
    /// Sets the `selfTransition` parameter.
    ///
    /// the self transition probabilities
    pub fn self_transition(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("selfTransition", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// minimum detected frequency
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `numberBinsPerSemitone` parameter.
    ///
    /// number of bins per semitone
    pub fn number_bins_per_semitone(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBinsPerSemitone", value)?;
        Ok(self)
    }
    /// Sets the `yinTrust` parameter.
    ///
    /// the yin trust parameter
    pub fn yin_trust(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("yinTrust", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchYinProbabilitiesHmm<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchYinProbabilitiesHmm {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchYinProbabilitiesHmm<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pitch_candidates`: the pitch candidates
    /// * `probabilities`: the pitch probabilities
    pub fn compute(
        &mut self,
        pitch_candidates: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        probabilities: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<PitchYinProbabilitiesHmmResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pitch_candidates", pitch_candidates)?;
        self.algorithm.set_input("probabilities", probabilities)?;
        Ok(PitchYinProbabilitiesHmmResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchYinProbabilitiesHmm<'a, crate::Initialized> {
    type Output = PitchYinProbabilitiesHmm<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchYinProbabilitiesHMM")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchYinProbabilitiesHmmResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchYinProbabilitiesHmmResult<'algorithm, 'result> {
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// pitch frequencies in Hz
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
}
