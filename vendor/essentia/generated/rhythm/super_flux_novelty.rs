/// Onset detection function for Superflux algorithm. See SuperFluxExtractor for
/// more details.
#[allow(dead_code)]
pub struct SuperFluxNovelty<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SuperFluxNovelty<'a, crate::Initialized> {
    /// Sets the `binWidth` parameter.
    ///
    /// filter width (number of frequency bins)
    pub fn bin_width(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binWidth", value)?;
        Ok(self)
    }
    /// Sets the `frameWidth` parameter.
    ///
    /// differentiation offset (compute the difference with the N-th previous frame)
    pub fn frame_width(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameWidth", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SuperFluxNovelty<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SuperFluxNovelty {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SuperFluxNovelty<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `bands`: the input bands spectrogram
    pub fn compute(
        &mut self,
        bands: impl crate::data::TryIntoDataContainer<crate::phantom::VectorVectorFloat>,
    ) -> Result<SuperFluxNoveltyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("bands", bands)?;
        Ok(SuperFluxNoveltyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SuperFluxNovelty<'a, crate::Initialized> {
    type Output = SuperFluxNovelty<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SuperFluxNovelty")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SuperFluxNoveltyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SuperFluxNoveltyResult<'algorithm, 'result> {
    /// Get the `differences` output from the computation result.
    ///
    /// # Description
    ///
    /// SuperFlux novelty curve
    pub fn differences(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("differences")?)
    }
}
