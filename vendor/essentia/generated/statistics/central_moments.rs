/// This algorithm extracts the 0th, 1st, 2nd, 3rd and 4th central moments of an
/// array. It returns a 5-tuple in which the index corresponds to the order of the
/// moment.
///
/// Central moments cannot be computed on arrays which size is less than 2, in which
/// case an exception is thrown.
///
/// Note: the 'mode' parameter defines whether to treat array values as a
/// probability distribution function (pdf) or as sample points of a distribution
/// (sample).
///
/// References:
///   [1] Sample Central Moment -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/SampleCentralMoment.html
///
///   [2] Central Moment - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Central_moment
#[allow(dead_code)]
pub struct CentralMoments<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> CentralMoments<'a, crate::Initialized> {
    /// Sets the `mode` parameter.
    ///
    /// compute central moments considering array values as a probability density
    /// function over array index or as sample points of a distribution
    pub fn mode(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("mode", value)?;
        Ok(self)
    }
    /// Sets the `range` parameter.
    ///
    /// the range of the input array, used for normalizing the results in the 'pdf' mode
    pub fn range(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("range", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        CentralMoments<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(CentralMoments {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> CentralMoments<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<CentralMomentsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(CentralMomentsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for CentralMoments<'a, crate::Initialized> {
    type Output = CentralMoments<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("CentralMoments")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CentralMomentsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CentralMomentsResult<'algorithm, 'result> {
    /// Get the `centralMoments` output from the computation result.
    ///
    /// # Description
    ///
    /// the central moments of the input array
    pub fn central_moments(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("centralMoments")?)
    }
}
