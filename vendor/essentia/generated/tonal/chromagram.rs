/// This algorithm computes the Constant-Q chromagram using FFT. See ConstantQ
/// algorithm for more details.
#[allow(dead_code)]
pub struct Chromagram<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Chromagram<'a, crate::Initialized> {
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
    /// Sets the `normalizeType` parameter.
    ///
    /// normalize type
    pub fn normalize_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalizeType", value)?;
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Chromagram<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Chromagram {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Chromagram<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ChromagramResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(ChromagramResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Chromagram<'a, crate::Initialized> {
    type Output = Chromagram<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Chromagram")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ChromagramResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ChromagramResult<'algorithm, 'result> {
    /// Get the `chromagram` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitude constant-Q chromagram
    pub fn chromagram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("chromagram")?)
    }
}
