/// This algorithm outputs if there is a cut at the beginning or at the end of
/// the audio by locating the first and last non-silent frames and comparing their
/// positions to the actual beginning and end of the audio. The input audio is
/// considered to be cut at the beginning (or the end) and the corresponding flag
/// is activated if the first (last) non-silent frame occurs before (after) the
/// configurable time threshold.
///
/// Notes: This algorithm is designed to operate on the entire (file) audio. In the
/// streaming mode, use it in combination with RealAccumulator.
/// The encoding/decoding process of lossy formats can introduce some padding at
/// the beginning/end of the file. E.g. an MP3 file encoded and decoded with LAME
/// using the default parameters will introduce a delay of 1104 samples [http://
/// lame.sourceforge.net/tech-FAQ.txt]. In this case, the maximumStartTime can be
/// increased by 1104 ÷ 44100 × 1000 = 25 ms to prevent misdetections.
#[allow(dead_code)]
pub struct StartStopCut<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> StartStopCut<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size for the internal power analysis
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `threshold` parameter.
    ///
    /// the threshold below which average energy is defined as silence [dB]
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Sets the `maximumStartTime` parameter.
    ///
    /// if the first non-silent frame occurs before maximumStartTime startCut is
    /// activated [ms]
    pub fn maximum_start_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maximumStartTime", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sample rate
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `maximumStopTime` parameter.
    ///
    /// if the last non-silent frame occurs after maximumStopTime to the end stopCut is
    /// activated [ms]
    pub fn maximum_stop_time(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maximumStopTime", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for the internal power analysis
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
        StartStopCut<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(StartStopCut {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> StartStopCut<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `audio`: the input audio
    pub fn compute(
        &mut self,
        audio: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<StartStopCutResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("audio", audio)?;
        Ok(StartStopCutResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for StartStopCut<'a, crate::Initialized> {
    type Output = StartStopCut<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("StartStopCut")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct StartStopCutResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> StartStopCutResult<'algorithm, 'result> {
    /// Get the `stopCut` output from the computation result.
    ///
    /// # Description
    ///
    /// 1 if there is a cut at the end of the audio
    pub fn stop_cut(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("stopCut")?)
    }
    /// Get the `startCut` output from the computation result.
    ///
    /// # Description
    ///
    /// 1 if there is a cut at the begining of the audio
    pub fn start_cut(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Int>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("startCut")?)
    }
}
