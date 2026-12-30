/// This algorithm computes the pitch salience function of a signal frame given
/// its spectral peaks. The salience function covers a pitch range of nearly
/// five octaves (i.e., 6000 cents), starting from the "referenceFrequency", and
/// is quantized into cent bins according to the specified "binResolution". The
/// salience of a given frequency is computed as the sum of the weighted energies
/// found at integer multiples (harmonics) of that frequency.
///
/// This algorithm is intended to receive its "frequencies" and "magnitudes"
/// inputs from the SpectralPeaks algorithm. The output is a vector of salience
/// values computed for the cent bins. The 0th bin corresponds to the specified
/// "referenceFrequency".
///
/// If both input vectors are empty (i.e., no spectral peaks are provided), a zero
/// salience function is returned. Input vectors must contain positive frequencies,
/// must not contain negative magnitudes and these input vectors must be of the
/// same size, otherwise an exception is thrown. It is highly recommended to avoid
/// erroneous peak duplicates (peaks of the same frequency occurring more than
/// once), but it is up to the user's own control and no exception will be thrown.
///
/// References:
///   [1] J. Salamon and E. Gómez, "Melody extraction from polyphonic music
///   signals using pitch contour characteristics," IEEE Transactions on Audio,
///   Speech, and Language Processing, vol. 20, no. 6, pp. 1759–1770, 2012.
#[allow(dead_code)]
pub struct PitchSalienceFunction<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PitchSalienceFunction<'a, crate::Initialized> {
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
    /// magnitude compression parameter (=0 for maximum compression, =1 for no
    /// compression)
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
    /// peak magnitude threshold (maximum allowed difference from the highest peak in
    /// dBs)
    pub fn magnitude_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("magnitudeThreshold", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PitchSalienceFunction<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PitchSalienceFunction {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PitchSalienceFunction<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the spectral peaks [Hz]
    /// * `magnitudes`: the magnitudes of the spectral peaks
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PitchSalienceFunctionResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        Ok(PitchSalienceFunctionResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PitchSalienceFunction<'a, crate::Initialized> {
    type Output = PitchSalienceFunction<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PitchSalienceFunction")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PitchSalienceFunctionResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PitchSalienceFunctionResult<'algorithm, 'result> {
    /// Get the `salienceFunction` output from the computation result.
    ///
    /// # Description
    ///
    /// array of the quantized pitch salience values
    pub fn salience_function(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("salienceFunction")?)
    }
}
