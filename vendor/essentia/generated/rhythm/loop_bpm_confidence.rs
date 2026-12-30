/// This algorithm takes an audio signal and a BPM estimate for that signal and
/// predicts the reliability of the BPM estimate in a value from 0 to 1. The audio
/// signal is assumed to be a musical loop with constant tempo. The confidence
/// returned is based on comparing the duration of the signal with multiples of the
/// BPM estimate (see [1] for more details).
///
/// References:
///   [1] Font, F., & Serra, X. (2016). Tempo Estimation for Music Loops and a
/// Simple Confidence Measure.
///   Proceedings of the International Society for Music Information Retrieval
/// Conference (ISMIR).
///
#[allow(dead_code)]
pub struct LoopBpmConfidence<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LoopBpmConfidence<'a, crate::Initialized> {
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
        LoopBpmConfidence<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LoopBpmConfidence {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LoopBpmConfidence<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: loop audio signal
    /// * `bpm_estimate`: estimated BPM for the audio signal (will be rounded to nearest
    /// integer)
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        bpm_estimate: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<LoopBpmConfidenceResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        self.algorithm.set_input("bpm_estimate", bpm_estimate)?;
        Ok(LoopBpmConfidenceResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LoopBpmConfidence<'a, crate::Initialized> {
    type Output = LoopBpmConfidence<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LoopBpmConfidence")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LoopBpmConfidenceResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LoopBpmConfidenceResult<'algorithm, 'result> {
    /// Get the `confidence` output from the computation result.
    ///
    /// # Description
    ///
    /// confidence value for the BPM estimation
    pub fn confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("confidence")?)
    }
}
