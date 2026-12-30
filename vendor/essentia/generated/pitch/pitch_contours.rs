/// This algorithm tracks a set of predominant pitch contours of an audio signal.
/// This algorithm is intended to receive its "frequencies" and "magnitudes" inputs
/// from the PitchSalienceFunctionPeaks algorithm outputs aggregated over all frames
/// in the sequence. The output is a vector of estimated melody pitch values.
///
/// When input vectors differ in size, an exception is thrown. Input vectors must
/// not contain negative salience values otherwise an exception is thrown. Avoiding
/// erroneous peak duplicates (peaks of the same cent bin) is up to the user's own
/// control and is highly recommended, but no exception will be thrown.
///
/// Recommended processing chain: (see [1]): EqualLoudness -> frame slicing with
/// sample rate = 44100, frame size = 2048, hop size = 128 -> Windowing with Hann,
/// x4 zero padding -> Spectrum -> SpectralPeaks -> PitchSalienceFunction (10 cents
/// bin resolution) -> PitchSalienceFunctionPeaks.
///
/// References:
///   [1] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
#[allow(dead_code)]
pub struct PitchContours<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchContours<'a, crate::Initialized> {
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
    /// Sets the `pitchContinuity` parameter.
    ///
    /// pitch continuity cue (maximum allowed pitch change durig 1 ms time period)
    /// [cents]
    pub fn pitch_continuity(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("pitchContinuity", value)?;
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
    /// Sets the `timeContinuity` parameter.
    ///
    /// time continuity cue (the maximum allowed gap duration for a pitch contour) [ms]
    pub fn time_continuity(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("timeContinuity", value)?;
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
    /// Sets the `minDuration` parameter.
    ///
    /// the minimum allowed contour duration [ms]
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
        PitchContours<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchContours {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchContours<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `peak_saliences`: frame-wise array of values of salience function peaks
    /// * `peak_bins`: frame-wise array of cent bins corresponding to pitch salience
    /// function peaks
    pub fn compute(
        &mut self,
        peak_saliences: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        peak_bins: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<PitchContoursResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("peak_saliences", peak_saliences)?;
        self.algorithm.set_input("peak_bins", peak_bins)?;
        Ok(PitchContoursResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchContours<'a, crate::Initialized> {
    type Output = PitchContours<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchContours")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchContoursResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchContoursResult<'algorithm, 'result> {
    /// Get the `contoursStartTimes` output from the computation result.
    ///
    /// # Description
    ///
    /// array of start times of each contour [s]
    pub fn contours_start_times(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("contoursStartTimes")?)
    }
    /// Get the `contoursSaliences` output from the computation result.
    ///
    /// # Description
    ///
    /// array of frame-wise vectors of pitch saliences representing each contour
    pub fn contours_saliences(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("contoursSaliences")?)
    }
    /// Get the `duration` output from the computation result.
    ///
    /// # Description
    ///
    /// time duration of the input signal [s]
    pub fn duration(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("duration")?)
    }
    /// Get the `contoursBins` output from the computation result.
    ///
    /// # Description
    ///
    /// array of frame-wise vectors of cent bin values representing each contour
    pub fn contours_bins(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("contoursBins")?)
    }
}
