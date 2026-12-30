/// This algorithm extracts peaks from a spectrum. It is important to note that the
/// peak algorithm is independent of an input that is linear or in dB, so one has to
/// adapt the threshold to fit with the type of data fed to it. The algorithm relies
/// on PeakDetection algorithm which is run with parabolic interpolation [1]. The
/// exactness of the peak-searching depends heavily on the windowing type. It gives
/// best results with dB input, a blackman-harris 92dB window and interpolation
/// set to true. According to [1], spectral peak frequencies tend to be about
/// twice as accurate when dB magnitude is used rather than just linear magnitude.
/// For further information about the peak detection, see the description of the
/// PeakDetection algorithm.
///
/// It is recommended that the input "spectrum" be computed by the Spectrum
/// algorithm. This algorithm uses PeakDetection. See documentation for possible
/// exceptions and input requirements on input "spectrum".
///
/// References:
///   [1] Peak Detection,
///   http://ccrma.stanford.edu/~jos/parshl/Peak_Detection_Steps_3.html
#[allow(dead_code)]
pub struct SpectralPeaks<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectralPeaks<'a, crate::Initialized> {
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpectralPeaks<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectralPeaks {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectralPeaks<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectralPeaksResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(SpectralPeaksResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpectralPeaks<'a, crate::Initialized> {
    type Output = SpectralPeaks<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectralPeaks")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectralPeaksResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectralPeaksResult<'algorithm, 'result> {
    /// Get the `frequencies` output from the computation result.
    ///
    /// # Description
    ///
    /// the frequencies of the spectral peaks [Hz]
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
    /// the magnitudes of the spectral peaks
    pub fn magnitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("magnitudes")?)
    }
}
