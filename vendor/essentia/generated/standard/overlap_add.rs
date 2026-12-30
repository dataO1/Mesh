/// This algorithm returns the output of an overlap-add process for a sequence of
/// frames of an audio signal. It considers that the input audio frames are windowed
/// audio signals. Giving the size of the frame and the hop size, overlapping and
/// adding consecutive frames will produce a continuous signal. A normalization gain
/// can be passed as a parameter.
///
/// Empty input signals will raise an exception.
///
/// References:
///   [1] Overlap–add method - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Overlap-add_method
#[allow(dead_code)]
pub struct OverlapAdd<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> OverlapAdd<'a, crate::Initialized> {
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
    /// Sets the `gain` parameter.
    ///
    /// the normalization gain that scales the output signal. Useful for IFFT output
    pub fn gain(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("gain", value)?;
        Ok(self)
    }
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        OverlapAdd<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(OverlapAdd {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> OverlapAdd<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the windowed input audio frame
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<OverlapAddResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(OverlapAddResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for OverlapAdd<'a, crate::Initialized> {
    type Output = OverlapAdd<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("OverlapAdd")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct OverlapAddResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> OverlapAddResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the output overlap-add audio signal frame
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
