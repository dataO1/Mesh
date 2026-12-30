/// This algorithm computes the first 5 raw moments of an array. The output array
/// is of size 6 because the zero-ith moment is used for padding so that the first
/// moment corresponds to index 1.
///
/// Note:
///   This algorithm has a range parameter, which usually represents a frequency
/// (results will range from 0 to range). For a spectral centroid, the range should
/// be equal to samplerate / 2. For an audio centroid, the frequency range should be
/// equal to (audio_size-1) / samplerate.
///
/// An exception is thrown if the input array's size is smaller than 2.
///
/// References:
///   [1] Raw Moment -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/RawMoment.html
#[allow(dead_code)]
pub struct RawMoments<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> RawMoments<'a, crate::Initialized> {
    /// Sets the `range` parameter.
    ///
    /// the range of the input array, used for normalizing the results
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
        RawMoments<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(RawMoments {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> RawMoments<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<RawMomentsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(RawMomentsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for RawMoments<'a, crate::Initialized> {
    type Output = RawMoments<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("RawMoments")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct RawMomentsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> RawMomentsResult<'algorithm, 'result> {
    /// Get the `rawMoments` output from the computation result.
    ///
    /// # Description
    ///
    /// the (raw) moments of the input array
    pub fn raw_moments(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("rawMoments")?)
    }
}
