/// This algorithm computes the sine model analysis.
///
/// It is recommended that the input "spectrum" be computed by the Spectrum
/// algorithm. This algorithm uses PeakDetection. See documentation for possible
/// exceptions and input requirements on input "spectrum".
///
/// References:
///   [1] Peak Detection,
///   http://ccrma.stanford.edu/~jos/parshl/Peak_Detection_Steps_3.html
#[allow(dead_code)]
pub struct SineModelAnal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SineModelAnal<'a, crate::Initialized> {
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
    /// Sets the `freqDevOffset` parameter.
    ///
    /// minimum frequency deviation at 0Hz
    pub fn freq_dev_offset(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("freqDevOffset", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SineModelAnal<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SineModelAnal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SineModelAnal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `fft`: the input frame
    pub fn compute(
        &mut self,
        fft: impl crate::data::TryIntoDataContainer<crate::phantom::VectorComplex>,
    ) -> Result<SineModelAnalResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("fft", fft)?;
        Ok(SineModelAnalResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SineModelAnal<'a, crate::Initialized> {
    type Output = SineModelAnal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SineModelAnal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SineModelAnalResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SineModelAnalResult<'algorithm, 'result> {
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
}
