/// This algorithm outputs a stereo signal given left and right channel separately.
#[allow(dead_code)]
pub struct StereoMuxer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StereoMuxer<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        StereoMuxer<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StereoMuxer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StereoMuxer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `right`: the right channel of the audio signal
    /// * `left`: the left channel of the audio signal
    pub fn compute(
        &mut self,
        right: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        left: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<StereoMuxerResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("right", right)?;
        self.algorithm.set_input("left", left)?;
        Ok(StereoMuxerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for StereoMuxer<'a, crate::Initialized> {
    type Output = StereoMuxer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StereoMuxer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StereoMuxerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StereoMuxerResult<'algorithm, 'result> {
    /// Get the `audio` output from the computation result.
    ///
    /// # Description
    ///
    /// the audio signal
    pub fn audio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorStereoSample>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("audio")?)
    }
}
