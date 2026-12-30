/// This algorithm outputs left and right channel separately given a stereo signal.
/// If the signal is monophonic, it outputs a zero signal on the right channel.
#[allow(dead_code)]
pub struct StereoDemuxer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StereoDemuxer<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        StereoDemuxer<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StereoDemuxer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StereoDemuxer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `audio`: the audio signal
    pub fn compute(
        &mut self,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorStereoSample>,
    ) -> Result<StereoDemuxerResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("audio", audio)?;
        Ok(StereoDemuxerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for StereoDemuxer<'a, crate::Initialized> {
    type Output = StereoDemuxer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StereoDemuxer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StereoDemuxerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StereoDemuxerResult<'algorithm, 'result> {
    /// Get the `right` output from the computation result.
    ///
    /// # Description
    ///
    /// the right channel of the audio signal
    pub fn right(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("right")?)
    }
    /// Get the `left` output from the computation result.
    ///
    /// # Description
    ///
    /// the left channel of the audio signal
    pub fn left(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("left")?)
    }
}
