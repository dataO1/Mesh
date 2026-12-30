/// This algorithm estimates the BPM of audio loops. It internally uses
/// PercivalBpmEstimator algorithm to produce a BPM estimate and LoopBpmConfidence
/// to asses the reliability of the estimate. If the provided estimate is below
/// the given confidenceThreshold, the algorithm outputs a BPM 0.0, otherwise it
/// outputs the estimated BPM. For more details on the BPM estimation method and the
/// confidence measure please check the used algorithms.
#[allow(dead_code)]
pub struct LoopBpmEstimator<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LoopBpmEstimator<'a, crate::Initialized> {
    /// Sets the `confidenceThreshold` parameter.
    ///
    /// confidence threshold below which bpm estimate will be considered unreliable
    pub fn confidence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("confidenceThreshold", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        LoopBpmEstimator<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LoopBpmEstimator {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LoopBpmEstimator<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LoopBpmEstimatorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(LoopBpmEstimatorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LoopBpmEstimator<'a, crate::Initialized> {
    type Output = LoopBpmEstimator<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LoopBpmEstimator")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LoopBpmEstimatorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LoopBpmEstimatorResult<'algorithm, 'result> {
    /// Get the `bpm` output from the computation result.
    ///
    /// # Description
    ///
    /// the estimated bpm (will be 0 if unsure)
    pub fn bpm(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bpm")?)
    }
}
