/// This algorithm computes Constant Q Transform using the FFT for fast calculation.
/// It transforms a windowed audio frame into the log frequency domain.
///
/// References:
///   [1] Constant Q transform - Wikipedia, the free encyclopedia,
///   https://en.wikipedia.org/wiki/Constant_Q_transform
///   [2] Brown, J. C., & Puckette, M. S. (1992). An efficient algorithm for the
///   calculation of a constant Q transform. The Journal of the Acoustical Society
///   of America, 92(5), 2698-2701.
///   [3] Schörkhuber, C., & Klapuri, A. (2010). Constant-Q transform toolbox for
///   music processing. In 7th Sound and Music Computing Conference, Barcelona,
///   Spain (pp. 3-64).
#[allow(dead_code)]
pub struct ConstantQ<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ConstantQ<'a, crate::Initialized> {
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
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<ConstantQ<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(ConstantQ {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ConstantQ<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the windowed input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ConstantQResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(ConstantQResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for ConstantQ<'a, crate::Initialized> {
    type Output = ConstantQ<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ConstantQ")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ConstantQResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ConstantQResult<'algorithm, 'result> {
    /// Get the `constantq` output from the computation result.
    ///
    /// # Description
    ///
    /// the Constant Q transform
    pub fn constantq(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("constantq")?)
    }
}
