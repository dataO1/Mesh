/// This algorithm slices the input buffer into frames. It returns a frame of a
/// constant size and jumps a constant amount of samples forward in the buffer on
/// every compute() call until no more frames can be extracted; empty frame vectors
/// are returned afterwards. Incomplete frames (frames starting before the beginning
/// of the input buffer or going past its end) are zero-padded or dropped according
/// to the "validFrameThresholdRatio" parameter.
///
/// The algorithm outputs as many frames as needed to consume all the information
/// contained in the input buffer. Depending on the "startFromZero" parameter:
///   - startFromZero = true: a frame is the last one if its end position is at or
/// beyond the end of the stream. The last frame will be zero-padded if its size is
/// less than "frameSize"
///   - startFromZero = false: a frame is the last one if its center position is at
/// or beyond the end of the stream
/// In both cases the start time of the last frame is never beyond the end of the
/// stream.
#[allow(dead_code)]
pub struct FrameCutter<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FrameCutter<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size between frames
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the output frame size
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `validFrameThresholdRatio` parameter.
    ///
    /// frames smaller than this ratio will be discarded, those larger will be zero-
    /// padded to a full frame (i.e. a value of 0 will never discard frames and a value
    /// of 1 will only keep frames that are of length 'frameSize')
    pub fn valid_frame_threshold_ratio(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("validFrameThresholdRatio", value)?;
        Ok(self)
    }
    /// Sets the `lastFrameToEndOfFile` parameter.
    ///
    /// whether the beginning of the last frame should reach the end of file. Only
    /// applicable if startFromZero is true
    pub fn last_frame_to_end_of_file(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("lastFrameToEndOfFile", value)?;
        Ok(self)
    }
    /// Sets the `startFromZero` parameter.
    ///
    /// whether to start the first frame at time 0 (centered at frameSize/2) if true, or
    /// -frameSize/2 otherwise (zero-centered)
    pub fn start_from_zero(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("startFromZero", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FrameCutter<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FrameCutter {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FrameCutter<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the buffer from which to read data
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FrameCutterResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(FrameCutterResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for FrameCutter<'a, crate::Initialized> {
    type Output = FrameCutter<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FrameCutter")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FrameCutterResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FrameCutterResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the frame to write to
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
