/// This algorithm computes the median of an array. When there is an odd number
/// of numbers, the median is simply the middle number. For example, the median of
/// 2, 4, and 7 is 4. When there is an even number of numbers, the median is the
/// mean of the two middle numbers. Thus, the median of the numbers 2, 4, 7, 12 is
/// (4+7)/2 = 5.5. See [1] for more info.
///
/// References:
///   [1] Statistical Median -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/StatisticalMedian.html
#[allow(dead_code)]
pub struct Median<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Median<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Median<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Median {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Median<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array (must be non-empty)
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MedianResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(MedianResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Median<'a, crate::Initialized> {
    type Output = Median<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Median")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MedianResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MedianResult<'algorithm, 'result> {
    /// Get the `median` output from the computation result.
    ///
    /// # Description
    ///
    /// the median of the input array
    pub fn median(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("median")?)
    }
}
