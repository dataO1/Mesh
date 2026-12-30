/// This algorithm returns the first-order derivative of an input signal. That is,
/// for each input value it returns the value minus the previous one.
#[allow(dead_code)]
pub struct Derivative<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Derivative<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Derivative<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Derivative {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Derivative<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<DerivativeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(DerivativeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Derivative<'a, crate::Initialized> {
    type Output = Derivative<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Derivative")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DerivativeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DerivativeResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the derivative of the input signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
