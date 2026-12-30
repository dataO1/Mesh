/// This algorithm computes the median filtered version of the input signal giving
/// the kernel size as detailed in [1].
///
/// References:
///   [1] Median Filter -- from Wikipedia.org,
///   https://en.wikipedia.org/wiki/Median_filter
#[allow(dead_code)]
pub struct MedianFilter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> MedianFilter<'a, crate::Initialized> {
    /// Sets the `kernelSize` parameter.
    ///
    /// scalar giving the size of the median filter window. Must be odd
    pub fn kernel_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("kernelSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        MedianFilter<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(MedianFilter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> MedianFilter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array (must be non-empty)
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<MedianFilterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(MedianFilterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for MedianFilter<'a, crate::Initialized> {
    type Output = MedianFilter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("MedianFilter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MedianFilterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MedianFilterResult<'algorithm, 'result> {
    /// Get the `filteredArray` output from the computation result.
    ///
    /// # Description
    ///
    /// the median-filtered input array
    pub fn filtered_array(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("filteredArray")?)
    }
}
