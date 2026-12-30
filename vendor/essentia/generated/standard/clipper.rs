/// This algorithm clips the input signal to fit its values into a specified
/// interval.
///
/// References:
///   [1] Clipping - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Clipping_%28audio%29
#[allow(dead_code)]
pub struct Clipper<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Clipper<'a, crate::Initialized> {
    /// Sets the `min` parameter.
    ///
    /// the minimum value below which the signal will be clipped
    pub fn min(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("min", value)?;
        Ok(self)
    }
    /// Sets the `max` parameter.
    ///
    /// the maximum value above which the signal will be clipped
    pub fn max(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("max", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Clipper<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Clipper {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Clipper<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ClipperResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(ClipperResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Clipper<'a, crate::Initialized> {
    type Output = Clipper<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Clipper")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ClipperResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ClipperResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the output signal with the added noise
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
