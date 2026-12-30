/// This algorithm computes the magnitude of the Constant-Q spectrum. See ConstantQ
/// algorithm for more details.
#[allow(dead_code)]
pub struct SpectrumCq<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectrumCq<'a, crate::Initialized> {
    /// Sets the `minFrequency` parameter.
    ///
    /// minimum frequency [Hz]
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// FFT sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `threshold` parameter.
    ///
    /// bins whose magnitude is below this quantile are discarded
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Sets the `binsPerOctave` parameter.
    ///
    /// number of bins per octave
    pub fn bins_per_octave(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binsPerOctave", value)?;
        Ok(self)
    }
    /// Sets the `zeroPhase` parameter.
    ///
    /// a boolean value that enables zero-phase windowing. Input audio frames should be
    /// windowed with the same phase mode
    pub fn zero_phase(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("zeroPhase", value)?;
        Ok(self)
    }
    /// Sets the `numberBins` parameter.
    ///
    /// number of frequency bins, starting at minFrequency
    pub fn number_bins(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBins", value)?;
        Ok(self)
    }
    /// Sets the `scale` parameter.
    ///
    /// filters scale. Larger values use longer windows
    pub fn scale(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("scale", value)?;
        Ok(self)
    }
    /// Sets the `minimumKernelSize` parameter.
    ///
    /// minimum size allowed for frequency kernels
    pub fn minimum_kernel_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumKernelSize", value)?;
        Ok(self)
    }
    /// Sets the `windowType` parameter.
    ///
    /// the window type
    pub fn window_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowType", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpectrumCq<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectrumCq {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectrumCq<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectrumCqResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(SpectrumCqResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for SpectrumCq<'a, crate::Initialized> {
    type Output = SpectrumCq<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectrumCQ")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectrumCqResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectrumCqResult<'algorithm, 'result> {
    /// Get the `spectrumCQ` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitude constant-Q spectrum
    pub fn spectrum_cq(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectrumCQ")?)
    }
}
