/// This algorithm extracts treble and bass chromagrams from a sequence of log-
/// frequency spectrum frames.
/// On this representation, two processing steps are performed:
///   -tuning, after which each centre bin (i.e. bin 2, 5, 8, ...) corresponds to a
/// semitone, even if the tuning of the piece deviates from 440 Hz standard pitch.
///   -running standardisation: subtraction of the running mean, division by the
/// running standard deviation. This has a spectral whitening effect.
/// This code is ported from NNLS Chroma [1, 2]. To achieve similar results follow
/// this processing chain:
/// frame slicing with sample rate = 44100, frame size = 16384, hop size = 2048 ->
/// Windowing with Hann and no normalization -> Spectrum -> LogSpectrum.
///
/// References:
///   [1] Mauch, M., & Dixon, S. (2010, August). Approximate Note Transcription
///   for the Improved Identification of Difficult Chords. In ISMIR (pp. 135-140).
///   [2] Chordino and NNLS Chroma,
///   http://www.isophonics.net/nnls-chroma
#[allow(dead_code)]
pub struct NnlsChroma<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> NnlsChroma<'a, crate::Initialized> {
    /// Sets the `chromaNormalization` parameter.
    ///
    /// determines whether or how the chromagrams are normalised
    pub fn chroma_normalization(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("chromaNormalization", value)?;
        Ok(self)
    }
    /// Sets the `spectralWhitening` parameter.
    ///
    /// determines how much the log-frequency spectrum is whitened
    pub fn spectral_whitening(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("spectralWhitening", value)?;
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
    /// Sets the `spectralShape` parameter.
    ///
    ///  the shape of the notes in the NNLS dictionary
    pub fn spectral_shape(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("spectralShape", value)?;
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
    /// Sets the `tuningMode` parameter.
    ///
    /// local uses a local average for tuning, global uses all audio frames. Local
    /// tuning is only advisable when the tuning is likely to change over the audio
    pub fn tuning_mode(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tuningMode", value)?;
        Ok(self)
    }
    /// Sets the `useNNLS` parameter.
    ///
    /// toggle between NNLS approximate transcription and linear spectral mapping
    pub fn use_nnls(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("useNNLS", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        NnlsChroma<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(NnlsChroma {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> NnlsChroma<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `log_spectrogram`: log spectrum frames
    /// * `mean_tuning`: mean tuning frames
    /// * `local_tuning`: local tuning frames
    pub fn compute(
        &mut self,
        log_spectrogram: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
        mean_tuning: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        local_tuning: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<NnlsChromaResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("log_spectrogram", log_spectrogram)?;
        self.algorithm.set_input("mean_tuning", mean_tuning)?;
        self.algorithm.set_input("local_tuning", local_tuning)?;
        Ok(NnlsChromaResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for NnlsChroma<'a, crate::Initialized> {
    type Output = NnlsChroma<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("NNLSChroma")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct NnlsChromaResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> NnlsChromaResult<'algorithm, 'result> {
    /// Get the `tunedLogfreqSpectrum` output from the computation result.
    ///
    /// # Description
    ///
    /// Log frequency spectrum after tuning
    pub fn tuned_logfreq_spectrum(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tunedLogfreqSpectrum")?)
    }
    /// Get the `bassChromagram` output from the computation result.
    ///
    /// # Description
    ///
    ///  a 12-dimensional chromagram, restricted to the bass range
    pub fn bass_chromagram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bassChromagram")?)
    }
    /// Get the `chromagram` output from the computation result.
    ///
    /// # Description
    ///
    /// a 12-dimensional chromagram, restricted with mid-range emphasis
    pub fn chromagram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chromagram")?)
    }
    /// Get the `semitoneSpectrum` output from the computation result.
    ///
    /// # Description
    ///
    /// a spectral representation with one bin per semitone
    pub fn semitone_spectrum(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("semitoneSpectrum")?)
    }
}
