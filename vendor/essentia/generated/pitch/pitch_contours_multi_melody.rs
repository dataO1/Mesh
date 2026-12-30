/// This algorithm post-processes a set of pitch contours into a sequence of
/// mutliple f0 values in Hz.
/// This algorithm is intended to receive its "contoursBins", "contoursSaliences",
/// and "contoursStartTimes" inputs from the PitchContours algorithm. The "duration"
/// input corresponds to the time duration of the input signal. The output is a
/// vector of vectors of estimated pitch values for each frame.
///
/// When input vectors differ in size, or "numberFrames" is negative, an exception
/// is thrown. Input vectors must not contain negative start indices nor negative
/// bin and salience values otherwise an exception is thrown.
///
/// References:
///   [1] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
#[allow(dead_code)]
pub struct PitchContoursMultiMelody<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchContoursMultiMelody<'a, crate::Initialized> {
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchContoursMultiMelody<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchContoursMultiMelody {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchContoursMultiMelody<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `contours_start_times`: array of the start times of each contour [s]
    /// * `contours_bins`: array of frame-wise vectors of cent bin values representing
    /// each contour
    /// * `duration`: time duration of the input signal [s]
    /// * `contours_saliences`: array of frame-wise vectors of pitch saliences
    /// representing each contour
    pub fn compute(
        &mut self,
        contours_start_times: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
        contours_bins: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        duration: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
        contours_saliences: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<PitchContoursMultiMelodyResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("contours_start_times", contours_start_times)?;
        self.algorithm.set_input("contours_bins", contours_bins)?;
        self.algorithm.set_input("duration", duration)?;
        self.algorithm.set_input("contours_saliences", contours_saliences)?;
        Ok(PitchContoursMultiMelodyResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchContoursMultiMelody<'a, crate::Initialized> {
    type Output = PitchContoursMultiMelody<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchContoursMultiMelody")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchContoursMultiMelodyResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchContoursMultiMelodyResult<'algorithm, 'result> {
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// vector of estimated pitch values (i.e., melody) [Hz]
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
}
