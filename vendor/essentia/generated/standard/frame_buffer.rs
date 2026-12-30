/// This algorithm buffers input non-overlapping audio frames into longer
/// overlapping frames with a hop sizes equal to input frame size.
///
/// In standard mode, each compute() call updates and outputs the gathered buffer.
///
/// Input frames can be of variate length. Input frames longer than the buffer size
/// will be cropped. Empty input frames will raise an exception.
#[allow(dead_code)]
pub struct FrameBuffer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FrameBuffer<'a, crate::Initialized> {
    /// Sets the `zeroPadding` parameter.
    ///
    /// initialize the buffer with zeros (output zero-padded buffer frames if `true`,
    /// otherwise output empty frames until a full buffer is accumulated)
    pub fn zero_padding(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("zeroPadding", value)?;
        Ok(self)
    }
    /// Sets the `bufferSize` parameter.
    ///
    /// the buffer size
    pub fn buffer_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bufferSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FrameBuffer<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FrameBuffer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FrameBuffer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FrameBufferResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(FrameBufferResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for FrameBuffer<'a, crate::Initialized> {
    type Output = FrameBuffer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FrameBuffer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FrameBufferResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FrameBufferResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the buffered audio frame
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
