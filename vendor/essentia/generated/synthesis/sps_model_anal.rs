/// This algorithm computes the stochastic model analysis.
///
/// It is recommended that the input "spectrum" be computed by the Spectrum
/// algorithm. This algorithm uses SineModelAnal. See documentation for possible
/// exceptions and input requirements on input "spectrum".
///
/// References:
///   https://github.com/MTG/sms-tools
///   http://mtg.upf.edu/technologies/sms
#[allow(dead_code)]
pub struct SpsModelAnal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpsModelAnal<'a, crate::Initialized> {
    /// Sets the `maxPeaks` parameter.
    ///
    /// the maximum number of returned peaks
    pub fn max_peaks(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxPeaks", value)?;
        Ok(self)
    }
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size between frames
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `fftSize` parameter.
    ///
    /// the size of the internal FFT size (full spectrum size)
    pub fn fft_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("fftSize", value)?;
        Ok(self)
    }
    /// Sets the `orderBy` parameter.
    ///
    /// the ordering type of the outputted peaks (ascending by frequency or descending
    /// by magnitude)
    pub fn order_by(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("orderBy", value)?;
        Ok(self)
    }
    /// Sets the `freqDevSlope` parameter.
    ///
    /// slope increase of minimum frequency deviation
    pub fn freq_dev_slope(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("freqDevSlope", value)?;
        Ok(self)
    }
    /// Sets the `magnitudeThreshold` parameter.
    ///
    /// peaks below this given threshold are not outputted
    pub fn magnitude_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeThreshold", value)?;
        Ok(self)
    }
    /// Sets the `maxnSines` parameter.
    ///
    /// maximum number of sines per frame
    pub fn maxn_sines(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxnSines", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum frequency of the range to evaluate [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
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
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum frequency of the range to evaluate [Hz]
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `freqDevOffset` parameter.
    ///
    /// minimum frequency deviation at 0Hz
    pub fn freq_dev_offset(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("freqDevOffset", value)?;
        Ok(self)
    }
    /// Sets the `stocf` parameter.
    ///
    /// decimation factor used for the stochastic approximation
    pub fn stocf(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("stocf", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpsModelAnal<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpsModelAnal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpsModelAnal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpsModelAnalResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(SpsModelAnalResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for SpsModelAnal<'a, crate::Initialized> {
    type Output = SpsModelAnal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpsModelAnal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpsModelAnalResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpsModelAnalResult<'algorithm, 'result> {
    /// Get the `magnitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitudes of the sinusoidal peaks
    pub fn magnitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("magnitudes")?)
    }
    /// Get the `phases` output from the computation result.
    ///
    /// # Description
    ///
    /// the phases of the sinusoidal peaks
    pub fn phases(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("phases")?)
    }
    /// Get the `stocenv` output from the computation result.
    ///
    /// # Description
    ///
    /// the stochastic envelope
    pub fn stocenv(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("stocenv")?)
    }
    /// Get the `frequencies` output from the computation result.
    ///
    /// # Description
    ///
    /// the frequencies of the sinusoidal peaks [Hz]
    pub fn frequencies(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frequencies")?)
    }
}
