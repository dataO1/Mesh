/// This algorithm detects fade-in and fade-outs time positions in an audio signal
/// given a sequence of RMS values. It outputs two arrays containing the start/stop
/// points of fade-ins and fade-outs. The main hypothesis for the detection is that
/// an increase or decrease of the RMS over time in an audio file corresponds to a
/// fade-in or fade-out, repectively. Minimum and maximum mean-RMS-thresholds are
/// used to define where fade-in and fade-outs occur.
///
/// An exception is thrown if the input "rms" is empty.
///
/// References:
///   [1] Fade (audio engineering) - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Fade-in
#[allow(dead_code)]
pub struct FadeDetection<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FadeDetection<'a, crate::Initialized> {
    /// Sets the `cutoffLow` parameter.
    ///
    /// fraction of the average RMS to define the minimum threshold
    pub fn cutoff_low(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("cutoffLow", value)?;
        Ok(self)
    }
    /// Sets the `minLength` parameter.
    ///
    /// the minimum length to consider a fade-in/out [s]
    pub fn min_length(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minLength", value)?;
        Ok(self)
    }
    /// Sets the `cutoffHigh` parameter.
    ///
    /// fraction of the average RMS to define the maximum threshold
    pub fn cutoff_high(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("cutoffHigh", value)?;
        Ok(self)
    }
    /// Sets the `frameRate` parameter.
    ///
    /// the rate of frames used in calculation of the RMS [frames/s]
    pub fn frame_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FadeDetection<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FadeDetection {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FadeDetection<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `rms`: rms values array
    pub fn compute(
        &mut self,
        rms: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FadeDetectionResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("rms", rms)?;
        Ok(FadeDetectionResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for FadeDetection<'a, crate::Initialized> {
    type Output = FadeDetection<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FadeDetection")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FadeDetectionResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FadeDetectionResult<'algorithm, 'result> {
    /// Get the `fadeOut` output from the computation result.
    ///
    /// # Description
    ///
    /// 2D-array containing start/stop timestamps corresponding to fade-outs [s]
    /// (ordered chronologically)
    pub fn fade_out(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("fadeOut")?)
    }
    /// Get the `fadeIn` output from the computation result.
    ///
    /// # Description
    ///
    /// 2D-array containing start/stop timestamps corresponding to fade-ins [s] (ordered
    /// chronologically)
    pub fn fade_in(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("fadeIn")?)
    }
}
