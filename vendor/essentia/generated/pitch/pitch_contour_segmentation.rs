/// This algorithm converts a pitch sequence estimated from an audio signal into a
/// set of discrete note events. Each note is defined by its onset time, duration
/// and MIDI pitch value, quantized to the equal tempered scale.
///
/// Note segmentation is performed based on pitch contour characteristics (island
/// building) and signal RMS. Notes below an adjustable minimum duration are
/// rejected.
///
/// References:
///   [1] R. J. McNab et al., "Signal processing for melody transcription," in Proc.
///   Proc. 19th Australasian Computer Science Conf., 1996
#[allow(dead_code)]
pub struct PitchContourSegmentation<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchContourSegmentation<'a, crate::Initialized> {
    /// Sets the `tuningFrequency` parameter.
    ///
    /// tuning reference frequency  [Hz]
    pub fn tuning_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuningFrequency", value)?;
        Ok(self)
    }
    /// Sets the `pitchDistanceThreshold` parameter.
    ///
    /// pitch threshold for note segmentation [cents]
    pub fn pitch_distance_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pitchDistanceThreshold", value)?;
        Ok(self)
    }
    /// Sets the `rmsThreshold` parameter.
    ///
    /// zscore threshold for note segmentation
    pub fn rms_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rmsThreshold", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// hop size of the extracted pitch
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// sample rate of the audio signal
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `minDuration` parameter.
    ///
    /// minimum note duration [s]
    pub fn min_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minDuration", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchContourSegmentation<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchContourSegmentation {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchContourSegmentation<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pitch`: estimated pitch contour [Hz]
    /// * `signal`: input audio signal
    pub fn compute(
        &mut self,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchContourSegmentationResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pitch", pitch)?;
        self.algorithm.set_input("signal", signal)?;
        Ok(PitchContourSegmentationResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchContourSegmentation<'a, crate::Initialized> {
    type Output = PitchContourSegmentation<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchContourSegmentation")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchContourSegmentationResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchContourSegmentationResult<'algorithm, 'result> {
    /// Get the `MIDIpitch` output from the computation result.
    ///
    /// # Description
    ///
    /// quantized MIDI pitch value
    pub fn mid_ipitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("MIDIpitch")?)
    }
    /// Get the `onset` output from the computation result.
    ///
    /// # Description
    ///
    /// note onset times [s]
    pub fn onset(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("onset")?)
    }
    /// Get the `duration` output from the computation result.
    ///
    /// # Description
    ///
    /// note durations [s]
    pub fn duration(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("duration")?)
    }
}
