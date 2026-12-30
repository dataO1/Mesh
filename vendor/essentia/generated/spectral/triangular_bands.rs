/// This algorithm computes energy in triangular frequency bands of a spectrum. The
/// arbitrary number of overlapping bands can be specified. For each band the power-
/// spectrum (mag-squared) is summed.
///
/// Parameter "frequencyBands" must contain at least two frequencies, they all must
/// be positive and must be ordered ascentdantly, otherwise an exception will be
/// thrown. TriangularBands is only defined for spectrum, which size is greater
/// than 1.
#[allow(dead_code)]
pub struct TriangularBands<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TriangularBands<'a, crate::Initialized> {
    /// Sets the `normalize` parameter.
    ///
    /// spectrum bin weights to use for each triangular band: 'unit_max' to make each
    /// triangle vertex equal to 1, 'unit_sum' to make each triangle area equal to 1
    /// summing the actual weights of spectrum bins, 'unit_area' to make each triangle
    /// area equal to 1 normalizing the weights of each triangle by its bandwidth
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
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
    /// Sets the `weighting` parameter.
    ///
    /// type of weighting function for determining triangle area
    pub fn weighting(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weighting", value)?;
        Ok(self)
    }
    /// Sets the `frequencyBands` parameter.
    ///
    /// list of frequency ranges into which the spectrum is divided (these must be in
    /// ascending order and connot contain duplicates),each triangle is build as x(i-
    /// 1)=0, x(i)=1, x(i+1)=0 over i, the resulting number of bands is size of input
    /// array - 2
    pub fn frequency_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frequencyBands", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        TriangularBands<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(TriangularBands {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TriangularBands<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum (must be greater than size one)
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TriangularBandsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(TriangularBandsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for TriangularBands<'a, crate::Initialized> {
    type Output = TriangularBands<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TriangularBands")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TriangularBandsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TriangularBandsResult<'algorithm, 'result> {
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
