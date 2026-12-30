/// This algorithm computes various onset detection functions. Detection values are
/// computed frame-wisely given an input signal. The output of this algorithm should
/// be post-processed in order to determine whether the frame contains an onset or
/// not. Namely, it could be fed to the Onsets algorithm.
/// The following method are available:
///   - 'infogain', the spectral difference measured by the modified information
/// gain [1]. For each frame, it accounts for energy change in between preceding
/// and consecutive frames, histogrammed together, in order to suppress short-term
/// variations on frame-by-frame basis.
///   - 'beat_emphasis', the beat emphasis function [1]. This function is a linear
/// combination of onset detection functions (complex spectral differences) in a
/// number of sub-bands, weighted by their beat strength computed over the entire
/// input signal.
/// Note:
///   - 'infogain' onset detection has been optimized for the default
/// sampleRate=44100Hz, frameSize=2048, hopSize=512.
///   - 'beat_emphasis' is optimized for a fixed resolution of 11.6ms, which
/// corresponds to the default sampleRate=44100Hz, frameSize=1024, hopSize=512.
///   Optimal performance of beat detection with TempoTapDegara is not guaranteed
/// for other settings.
///
/// References:
///   [1] S. Hainsworth and M. Macleod, "Onset detection in musical audio
///   signals," in International Computer Music Conference (ICMC’03), 2003,
///   pp. 163–6.
///
///   [2] M. E. P. Davies, M. D. Plumbley, and D. Eck, "Towards a musical beat
///   emphasis function," in IEEE Workshop on Applications of Signal Processing
///   to Audio and Acoustics, 2009. WASPAA  ’09, 2009, pp. 61–64.
#[allow(dead_code)]
pub struct OnsetDetectionGlobal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> OnsetDetectionGlobal<'a, crate::Initialized> {
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing onset detection function
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size for computing onset detection function
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `method` parameter.
    ///
    /// the method used for onset detection
    pub fn method(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("method", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        OnsetDetectionGlobal<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(OnsetDetectionGlobal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> OnsetDetectionGlobal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<OnsetDetectionGlobalResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(OnsetDetectionGlobalResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for OnsetDetectionGlobal<'a, crate::Initialized> {
    type Output = OnsetDetectionGlobal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("OnsetDetectionGlobal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct OnsetDetectionGlobalResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> OnsetDetectionGlobalResult<'algorithm, 'result> {
    /// Get the `onsetDetections` output from the computation result.
    ///
    /// # Description
    ///
    /// the frame-wise values of the detection function
    pub fn onset_detections(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("onsetDetections")?)
    }
}
