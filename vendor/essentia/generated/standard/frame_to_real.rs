/// This algorithm converts a sequence of input audio signal frames into a sequence
/// of audio samples.
///
/// Empty input signals will raise an exception.
#[allow(dead_code)]
pub struct FrameToReal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FrameToReal<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the overlap-add function is computed
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing the overlap-add process
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FrameToReal<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FrameToReal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FrameToReal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio frame
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FrameToRealResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(FrameToRealResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for FrameToReal<'a, crate::Initialized> {
    type Output = FrameToReal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FrameToReal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FrameToRealResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FrameToRealResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio samples
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
