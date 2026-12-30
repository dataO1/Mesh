/// This algorithm implements a maximum filter for 1d signal using van Herk/Gil-
/// Werman (HGW) algorithm.
///
/// References:
///   [1] Kutil, R., and Mraz, E., Short vector SIMD parallelization of maximum
/// filter,
///   Parallel Numerics 11: 70
#[allow(dead_code)]
pub struct MaxFilter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MaxFilter<'a, crate::Initialized> {
    /// Sets the `causal` parameter.
    ///
    /// use casual filter (window is behind current element otherwise it is centered
    /// around)
    pub fn causal(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("causal", value)?;
        Ok(self)
    }
    /// Sets the `width` parameter.
    ///
    /// the window size, even size is auto-resized to the next odd value in the non-
    /// casual case
    pub fn width(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("width", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<MaxFilter<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(MaxFilter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MaxFilter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: signal to be filtered
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MaxFilterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(MaxFilterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MaxFilter<'a, crate::Initialized> {
    type Output = MaxFilter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MaxFilter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MaxFilterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MaxFilterResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// filtered output
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
