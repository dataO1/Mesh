/// This algorithm computes features for tempo tracking to be used with the TempoTap
/// algorithm. See standard_rhythmextractor_tempotap in examples folder.
///
/// An exception is thrown if less than 1 band is given. An exception is also thrown
/// if the there are not an equal number of bands given as band-gains given.
///
/// Quality: outdated (the associated TempoTap algorithm is outdated, however it can
/// be potentially used as an onset detection function for other tempo estimation
/// algorithms although no evaluation has been done)
///
/// References:
///   [1] Algorithm by Fabien Gouyon and Simon Dixon. There is no reference at
///   the time of this writing.
#[allow(dead_code)]
pub struct TempoScaleBands<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TempoScaleBands<'a, crate::Initialized> {
    /// Sets the `frameTime` parameter.
    ///
    /// the frame rate in samples
    pub fn frame_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameTime", value)?;
        Ok(self)
    }
    /// Sets the `bandsGain` parameter.
    ///
    /// gain for each bands
    pub fn bands_gain(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bandsGain", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TempoScaleBands<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TempoScaleBands {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TempoScaleBands<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `bands`: the audio power spectrum divided into bands
    pub fn compute(
        &mut self,
        bands: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TempoScaleBandsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("bands", bands)?;
        Ok(TempoScaleBandsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TempoScaleBands<'a, crate::Initialized> {
    type Output = TempoScaleBands<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TempoScaleBands")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TempoScaleBandsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TempoScaleBandsResult<'algorithm, 'result> {
    /// Get the `scaledBands` output from the computation result.
    ///
    /// # Description
    ///
    /// the output bands after scaling
    pub fn scaled_bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("scaledBands")?)
    }
    /// Get the `cumulativeBands` output from the computation result.
    ///
    /// # Description
    ///
    /// cumulative sum of the output bands before scaling
    pub fn cumulative_bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("cumulativeBands")?)
    }
}
