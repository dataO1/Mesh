/// This algorithm extracts the locations of large tempo changes from a list of
/// beat ticks.
///
/// An exception is thrown if the input beats are not in ascending order and/or if
/// the input beats contain duplicate values.
///
/// Quality: experimental (non-reliable, poor accuracy).
///
/// References:
///   [1] Tempo Rubato - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Rubato
#[allow(dead_code)]
pub struct BpmRubato<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BpmRubato<'a, crate::Initialized> {
    /// Sets the `tolerance` parameter.
    ///
    /// minimum tempo deviation to look for
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `longRegionsPruningTime` parameter.
    ///
    /// time for the longest constant tempo region inside a rubato region [s]
    pub fn long_regions_pruning_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("longRegionsPruningTime", value)?;
        Ok(self)
    }
    /// Sets the `shortRegionsMergingTime` parameter.
    ///
    /// time for the shortest constant tempo region from one tempo region to another [s]
    pub fn short_regions_merging_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("shortRegionsMergingTime", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<BpmRubato<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(BpmRubato {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BpmRubato<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `beats`: list of detected beat ticks [s]
    pub fn compute(
        &mut self,
        beats: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BpmRubatoResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("beats", beats)?;
        Ok(BpmRubatoResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for BpmRubato<'a, crate::Initialized> {
    type Output = BpmRubato<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BpmRubato")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BpmRubatoResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BpmRubatoResult<'algorithm, 'result> {
    /// Get the `rubatoNumber` output from the computation result.
    ///
    /// # Description
    ///
    /// number of detected rubato regions
    pub fn rubato_number(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rubatoNumber")?)
    }
    /// Get the `rubatoStop` output from the computation result.
    ///
    /// # Description
    ///
    /// list of timestamps where the end of a rubato region was detected [s]
    pub fn rubato_stop(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rubatoStop")?)
    }
    /// Get the `rubatoStart` output from the computation result.
    ///
    /// # Description
    ///
    /// list of timestamps where the start of a rubato region was detected [s]
    pub fn rubato_start(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rubatoStart")?)
    }
}
