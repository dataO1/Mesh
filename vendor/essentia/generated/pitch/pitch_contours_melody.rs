/// This algorithm converts a set of pitch contours into a sequence of predominant
/// f0 values in Hz by taking the value of the most predominant contour in each
/// frame.
/// This algorithm is intended to receive its "contoursBins", "contoursSaliences",
/// and "contoursStartTimes" inputs from the PitchContours algorithm. The "duration"
/// input corresponds to the time duration of the input signal. The output is a
/// vector of estimated pitch values and a vector of confidence values.
///
/// Note that "pitchConfidence" can be negative in the case of "guessUnvoiced"=True:
/// the absolute values represent the confidence, negative values correspond to
/// segments for which non-salient contours where selected, zero values correspond
/// to non-voiced segments.
///
/// When input vectors differ in size, or "numberFrames" is negative, an exception
/// is thrown. Input vectors must not contain negative start indices nor negative
/// bin and salience values otherwise an exception is thrown.
///
/// Recommended processing chain: (see [1]): EqualLoudness -> frame slicing with
/// sample rate = 44100, frame size = 2048, hop size = 128 -> Windowing with
/// Hann, x4 zero padding -> Spectrum -> SpectralPeaks -> PitchSalienceFunction ->
/// PitchSalienceFunctionPeaks -> PitchContours.
///
/// References:
///   [1] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
#[allow(dead_code)]
pub struct PitchContoursMelody<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchContoursMelody<'a, crate::Initialized> {
    /// Sets the `binResolution` parameter.
    ///
    /// salience function bin resolution [cents]
    pub fn bin_resolution(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binResolution", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal (Hz)
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `referenceFrequency` parameter.
    ///
    /// the reference frequency for Hertz to cent convertion [Hz], corresponding to the
    /// 0th cent bin
    pub fn reference_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("referenceFrequency", value)?;
        Ok(self)
    }
    /// Sets the `filterIterations` parameter.
    ///
    /// number of interations for the octave errors / pitch outlier filtering process
    pub fn filter_iterations(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filterIterations", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size with which the pitch salience function was computed
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum allowed frequency for salience function peaks (ignore contours with
    /// peaks below) [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `voicingTolerance` parameter.
    ///
    /// allowed deviation below the average contour mean salience of all contours
    /// (fraction of the standard deviation)
    pub fn voicing_tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("voicingTolerance", value)?;
        Ok(self)
    }
    /// Sets the `voiceVibrato` parameter.
    ///
    /// detect voice vibrato
    pub fn voice_vibrato(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("voiceVibrato", value)?;
        Ok(self)
    }
    /// Sets the `guessUnvoiced` parameter.
    ///
    /// Estimate pitch for non-voiced segments by using non-salient contours when no
    /// salient ones are present in a frame
    pub fn guess_unvoiced(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("guessUnvoiced", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum allowed frequency for salience function peaks (ignore contours with
    /// peaks above) [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchContoursMelody<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchContoursMelody {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchContoursMelody<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `contours_saliences`: array of frame-wise vectors of pitch saliences
    /// representing each contour
    /// * `duration`: time duration of the input signal [s]
    /// * `contours_bins`: array of frame-wise vectors of cent bin values representing
    /// each contour
    /// * `contours_start_times`: array of the start times of each contour [s]
    pub fn compute(
        &mut self,
        contours_saliences: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        duration: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
        contours_bins: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        contours_start_times: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<PitchContoursMelodyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("contours_saliences", contours_saliences)?;
        self.algorithm.set_input("duration", duration)?;
        self.algorithm.set_input("contours_bins", contours_bins)?;
        self.algorithm.set_input("contours_start_times", contours_start_times)?;
        Ok(PitchContoursMelodyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchContoursMelody<'a, crate::Initialized> {
    type Output = PitchContoursMelody<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchContoursMelody")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchContoursMelodyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchContoursMelodyResult<'algorithm, 'result> {
    /// Get the `pitchConfidence` output from the computation result.
    ///
    /// # Description
    ///
    /// confidence with which the pitch was detected
    pub fn pitch_confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitchConfidence")?)
    }
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// vector of estimated pitch values (i.e., melody) [Hz]
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
}
