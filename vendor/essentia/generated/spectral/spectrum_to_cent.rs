/// This algorithm computes energy in triangular frequency bands of a spectrum
/// equally spaced on the cent scale. Each band is computed to have a constant
/// wideness in the cent scale. For each band the power-spectrum (mag-squared) is
/// summed.
///
/// Parameter "centBinResolution" should be and integer greater than 1, otherwise
/// an exception will be thrown. TriangularBands is only defined for spectrum, which
/// size is greater than 1.
#[allow(dead_code)]
pub struct SpectrumToCent<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectrumToCent<'a, crate::Initialized> {
    /// Sets the `log` parameter.
    ///
    /// compute log-energies (log2 (1 + energy))
    pub fn log(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("log", value)?;
        Ok(self)
    }
    /// Sets the `normalize` parameter.
    ///
    /// use unit area or vertex equal to 1 triangles.
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// use magnitude or power spectrum
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Sets the `bands` parameter.
    ///
    /// number of bins to compute. Default is 720 (6 octaves with the default
    /// 'centBinResolution')
    pub fn bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bands", value)?;
        Ok(self)
    }
    /// Sets the `inputSize` parameter.
    ///
    /// the size of the spectrum
    pub fn input_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inputSize", value)?;
        Ok(self)
    }
    /// Sets the `minimumFrequency` parameter.
    ///
    /// central frequency of the first band of the bank [Hz]
    pub fn minimum_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumFrequency", value)?;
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
    /// Sets the `centBinResolution` parameter.
    ///
    /// Width of each band in cents. Default is 10 cents
    pub fn cent_bin_resolution(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("centBinResolution", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpectrumToCent<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectrumToCent {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectrumToCent<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum (must be greater than size one)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectrumToCentResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(SpectrumToCentResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpectrumToCent<'a, crate::Initialized> {
    type Output = SpectrumToCent<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectrumToCent")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectrumToCentResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectrumToCentResult<'algorithm, 'result> {
    /// Get the `frequencies` output from the computation result.
    ///
    /// # Description
    ///
    /// the central frequency of each band
    pub fn frequencies(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frequencies")?)
    }
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy in each band
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
