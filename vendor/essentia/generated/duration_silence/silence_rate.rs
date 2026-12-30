/// This algorithm estimates if a frame is silent. Given a list of thresholds,
/// this algorithm creates a equally-sized list of outputs and returns 1 on a given
/// output whenever the instant power of the input frame is below the given output's
/// respective threshold, and returns 0 otherwise. This is done for each frame with
/// respect to all outputs. In other words, if a given frame's instant power is
/// below several given thresholds, then each of the corresponding outputs will emit
/// a 1.
#[allow(dead_code)]
pub struct SilenceRate<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SilenceRate<'a, crate::Initialized> {
    /// Sets the `thresholds` parameter.
    ///
    /// the threshold values
    pub fn thresholds(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("thresholds", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SilenceRate<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SilenceRate {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SilenceRate<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SilenceRateResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(SilenceRateResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for SilenceRate<'a, crate::Initialized> {
    type Output = SilenceRate<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SilenceRate")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SilenceRateResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SilenceRateResult<'algorithm, 'result> {}
