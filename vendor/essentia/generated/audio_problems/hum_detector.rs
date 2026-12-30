/// This algorithm detects low frequency tonal noises in the audio signal. First,
/// the steadiness of the Power Spectral Density (PSD) of the signal is computed by
/// measuring the quantile ratios as described in [1]. After this, the PitchContours
/// algorithm is used to keep track of the humming tones [2].
///
/// References:
///   [1] Brandt, M., & Bitzer, J. (2014). Automatic Detection of Hum in Audio
///   Signals. Journal of the Audio Engineering Society, 62(9), 584-595.
///
///   [2] J. Salamon and E. Gómez, Melody extraction from polyphonic music signals
///   using pitch contour characteristics, IEEE Transactions on Audio, Speech,
///   and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
#[allow(dead_code)]
pub struct HumDetector<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> HumDetector<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the loudness is computed [s]
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `timeContinuity` parameter.
    ///
    /// time continuity cue (the maximum allowed gap duration for a pitch contour) [s]
    pub fn time_continuity(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("timeContinuity", value)?;
        Ok(self)
    }
    /// Sets the `timeWindow` parameter.
    ///
    /// analysis time to use for the hum estimation [s]
    pub fn time_window(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("timeWindow", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size with which the loudness is computed [s]
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `Q0` parameter.
    ///
    /// low quantile
    pub fn q_0(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("Q0", value)?;
        Ok(self)
    }
    /// Sets the `Q1` parameter.
    ///
    /// high quatile
    pub fn q_1(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("Q1", value)?;
        Ok(self)
    }
    /// Sets the `detectionThreshold` parameter.
    ///
    /// the detection threshold for the peaks of the r matrix
    pub fn detection_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("detectionThreshold", value)?;
        Ok(self)
    }
    /// Sets the `maximumFrequency` parameter.
    ///
    /// maximum frequency to consider [Hz]
    pub fn maximum_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maximumFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minimumFrequency` parameter.
    ///
    /// minimum frequency to consider [Hz]
    pub fn minimum_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumFrequency", value)?;
        Ok(self)
    }
    /// Sets the `numberHarmonics` parameter.
    ///
    /// number of considered harmonics
    pub fn number_harmonics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberHarmonics", value)?;
        Ok(self)
    }
    /// Sets the `minimumDuration` parameter.
    ///
    /// minimun duration of the humming tones [s]
    pub fn minimum_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumDuration", value)?;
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
        HumDetector<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(HumDetector {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> HumDetector<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HumDetectorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(HumDetectorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for HumDetector<'a, crate::Initialized> {
    type Output = HumDetector<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HumDetector")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HumDetectorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HumDetectorResult<'algorithm, 'result> {
    /// Get the `starts` output from the computation result.
    ///
    /// # Description
    ///
    /// humming tones starts
    pub fn starts(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("starts")?)
    }
    /// Get the `r` output from the computation result.
    ///
    /// # Description
    ///
    /// the quantile ratios matrix
    pub fn r(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("r")?)
    }
    /// Get the `frequencies` output from the computation result.
    ///
    /// # Description
    ///
    /// humming tones frequencies
    pub fn frequencies(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frequencies")?)
    }
    /// Get the `saliences` output from the computation result.
    ///
    /// # Description
    ///
    /// humming tones saliences
    pub fn saliences(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("saliences")?)
    }
    /// Get the `ends` output from the computation result.
    ///
    /// # Description
    ///
    /// humming tones ends
    pub fn ends(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("ends")?)
    }
}
