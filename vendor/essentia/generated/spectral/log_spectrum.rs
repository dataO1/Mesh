/// This algorithm computes spectrum with logarithmically distributed frequency
/// bins. This code is ported from NNLS Chroma [1, 2].This algorithm also returns
/// a local tuning that is retrieved for input frame and a global tuning that is
/// updated with a moving average.
///
/// Note: As the algorithm uses moving averages that are updated every frame it
/// should be reset before  processing a new audio file. To do this call reset()
/// (or configure())
///
/// References:
///   [1] Mauch, M., & Dixon, S. (2010, August). Approximate Note Transcription
///   for the Improved Identification of Difficult Chords. In ISMIR (pp. 135-140).
///   [2] Chordino and NNLS Chroma,
///   http://www.isophonics.net/nnls-chroma
#[allow(dead_code)]
pub struct LogSpectrum<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LogSpectrum<'a, crate::Initialized> {
    /// Sets the `nOctave` parameter.
    ///
    /// the number of octave of the output vector
    pub fn n_octave(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("nOctave", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the input sample rate
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `rollOn` parameter.
    ///
    /// this removes low-frequency noise - useful in quiet recordings
    pub fn roll_on(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rollOn", value)?;
        Ok(self)
    }
    /// Sets the `binsPerSemitone` parameter.
    ///
    ///  bins per semitone
    pub fn bins_per_semitone(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binsPerSemitone", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the input frame size of the spectrum vector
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
        LogSpectrum<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LogSpectrum {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LogSpectrum<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: spectrum frame
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<LogSpectrumResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(LogSpectrumResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for LogSpectrum<'a, crate::Initialized> {
    type Output = LogSpectrum<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LogSpectrum")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LogSpectrumResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LogSpectrumResult<'algorithm, 'result> {
    /// Get the `meanTuning` output from the computation result.
    ///
    /// # Description
    ///
    /// normalized mean tuning frequency
    pub fn mean_tuning(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("meanTuning")?)
    }
    /// Get the `logFreqSpectrum` output from the computation result.
    ///
    /// # Description
    ///
    /// log frequency spectrum frame
    pub fn log_freq_spectrum(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("logFreqSpectrum")?)
    }
    /// Get the `localTuning` output from the computation result.
    ///
    /// # Description
    ///
    /// normalized local tuning frequency
    pub fn local_tuning(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("localTuning")?)
    }
}
