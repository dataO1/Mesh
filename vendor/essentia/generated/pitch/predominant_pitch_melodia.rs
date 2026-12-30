/// This algorithm estimates the fundamental frequency of the predominant melody
/// from polyphonic music signals using the MELODIA algorithm. It is specifically
/// suited for music with a predominent melodic element, for example the singing
/// voice melody in an accompanied singing recording. The approach [1] is based on
/// the creation and characterization of pitch contours, time continuous sequences
/// of pitch candidates grouped using auditory streaming cues. It furthermore
/// determines for each frame, if the predominant melody is present or not. To
/// this end, PitchSalienceFunction, PitchSalienceFunctionPeaks, PitchContours,
/// and PitchContoursMelody algorithms are employed. It is strongly advised to
/// use the default parameter values which are optimized according to [1] (where
/// further details are provided) except for minFrequency, maxFrequency, and
/// voicingTolerance, which will depend on your application.
///
/// The output is a vector of estimated melody pitch values and a vector of
/// confidence values. The first value corresponds to the beginning of the input
/// signal (time 0).
///
/// It is recommended to apply EqualLoudness on the input signal (see [1]) as a pre-
/// processing stage before running this algorithm.
///
/// Note that "pitchConfidence" can be negative in the case of "guessUnvoiced"=True:
/// the absolute values represent the confidence, negative values correspond to
/// segments for which non-salient contours where selected, zero values correspond
/// to non-voiced segments.
///
/// References:
///   [1] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
///
///   [2] http://mtg.upf.edu/technologies/melodia
///
///   [3] http://www.justinsalamon.com/melody-extraction
#[allow(dead_code)]
pub struct PredominantPitchMelodia<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PredominantPitchMelodia<'a, crate::Initialized> {
    /// Sets the `timeContinuity` parameter.
    ///
    /// time continuity cue (the maximum allowed gap duration for a pitch contour) [ms]
    pub fn time_continuity(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("timeContinuity", value)?;
        Ok(self)
    }
    /// Sets the `peakDistributionThreshold` parameter.
    ///
    /// allowed deviation below the peak salience mean over all frames (fraction of the
    /// standard deviation)
    pub fn peak_distribution_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("peakDistributionThreshold", value)?;
        Ok(self)
    }
    /// Sets the `guessUnvoiced` parameter.
    ///
    /// estimate pitch for non-voiced segments by using non-salient contours when no
    /// salient ones are present in a frame
    pub fn guess_unvoiced(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("guessUnvoiced", value)?;
        Ok(self)
    }
    /// Sets the `harmonicWeight` parameter.
    ///
    /// harmonic weighting parameter (weight decay ratio between two consequent
    /// harmonics, =1 for no decay)
    pub fn harmonic_weight(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("harmonicWeight", value)?;
        Ok(self)
    }
    /// Sets the `magnitudeCompression` parameter.
    ///
    /// magnitude compression parameter for the salience function (=0 for maximum
    /// compression, =1 for no compression)
    pub fn magnitude_compression(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeCompression", value)?;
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
    /// Sets the `magnitudeThreshold` parameter.
    ///
    /// spectral peak magnitude threshold (maximum allowed difference from the highest
    /// peak in dBs)
    pub fn magnitude_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeThreshold", value)?;
        Ok(self)
    }
    /// Sets the `peakFrameThreshold` parameter.
    ///
    /// per-frame salience threshold factor (fraction of the highest peak salience in
    /// a frame)
    pub fn peak_frame_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("peakFrameThreshold", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing pitch salience
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `filterIterations` parameter.
    ///
    /// number of iterations for the octave errors / pitch outlier filtering process
    pub fn filter_iterations(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filterIterations", value)?;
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
    /// Sets the `minDuration` parameter.
    ///
    /// the minimum allowed contour duration [ms]
    pub fn min_duration(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minDuration", value)?;
        Ok(self)
    }
    /// Sets the `referenceFrequency` parameter.
    ///
    /// the reference frequency for Hertz to cent conversion [Hz], corresponding to the
    /// 0th cent bin
    pub fn reference_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("referenceFrequency", value)?;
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
    /// Sets the `pitchContinuity` parameter.
    ///
    /// pitch continuity cue (maximum allowed pitch change during 1 ms time period)
    /// [cents]
    pub fn pitch_continuity(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pitchContinuity", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PredominantPitchMelodia<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PredominantPitchMelodia {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PredominantPitchMelodia<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PredominantPitchMelodiaResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(PredominantPitchMelodiaResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PredominantPitchMelodia<'a, crate::Initialized> {
    type Output = PredominantPitchMelodia<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PredominantPitchMelodia")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PredominantPitchMelodiaResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PredominantPitchMelodiaResult<'algorithm, 'result> {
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
    /// the estimated pitch values [Hz]
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
}
