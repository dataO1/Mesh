/// This algorithm computes a constant Q transform using non stationary Gabor frames
/// and returns a complex time-frequency representation of the input vector.
/// The implementation is inspired by the toolbox described in [1].
/// References:
///   [1] Schörkhuber, C., Klapuri, A., Holighaus, N., & Dörfler, M. (n.d.). A
/// Matlab Toolbox for Efficient Perfect Reconstruction Time-Frequency Transforms
/// with Log-Frequency Resolution.
#[allow(dead_code)]
pub struct NsgConstantQ<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> NsgConstantQ<'a, crate::Initialized> {
    /// Sets the `phaseMode` parameter.
    ///
    /// 'local' to use zero-centered filters. 'global' to use a phase mapping function
    /// as described in [1]
    pub fn phase_mode(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("phaseMode", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the desired sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `rasterize` parameter.
    ///
    /// hop sizes for each frequency channel. With 'none' each frequency channel
    /// is distinct. 'full' sets the hop sizes of all the channels to the smallest.
    /// 'piecewise' rounds down the hop size to a power of two
    pub fn rasterize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("rasterize", value)?;
        Ok(self)
    }
    /// Sets the `window` parameter.
    ///
    /// the type of window for the frequency filters. It is not recommended to change
    /// the default window.
    pub fn window(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("window", value)?;
        Ok(self)
    }
    /// Sets the `inputSize` parameter.
    ///
    /// the size of the input
    pub fn input_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inputSize", value)?;
        Ok(self)
    }
    /// Sets the `binsPerOctave` parameter.
    ///
    /// the number of bins per octave
    pub fn bins_per_octave(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("binsPerOctave", value)?;
        Ok(self)
    }
    /// Sets the `windowSizeFactor` parameter.
    ///
    /// window sizes are rounded to multiples of this
    pub fn window_size_factor(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowSizeFactor", value)?;
        Ok(self)
    }
    /// Sets the `gamma` parameter.
    ///
    /// The bandwidth of each filter is given by Bk = 1/Q * fk + gamma
    pub fn gamma(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("gamma", value)?;
        Ok(self)
    }
    /// Sets the `maxFrequency` parameter.
    ///
    /// the maximum frequency
    pub fn max_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minFrequency` parameter.
    ///
    /// the minimum frequency
    pub fn min_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minFrequency", value)?;
        Ok(self)
    }
    /// Sets the `minimumWindow` parameter.
    ///
    /// minimum size allowed for the windows
    pub fn minimum_window(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("minimumWindow", value)?;
        Ok(self)
    }
    /// Sets the `normalize` parameter.
    ///
    /// coefficient normalization
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        NsgConstantQ<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(NsgConstantQ {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> NsgConstantQ<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (vector)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<NsgConstantQResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(NsgConstantQResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for NsgConstantQ<'a, crate::Initialized> {
    type Output = NsgConstantQ<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("NSGConstantQ")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct NsgConstantQResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> NsgConstantQResult<'algorithm, 'result> {
    /// Get the `constantqnf` output from the computation result.
    ///
    /// # Description
    ///
    /// the Nyquist band transform of the input frame. Only needed for the inverse
    /// transform
    pub fn constantqnf(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("constantqnf")?)
    }
    /// Get the `constantqdc` output from the computation result.
    ///
    /// # Description
    ///
    /// the DC band transform of the input frame. Only needed for the inverse transform
    pub fn constantqdc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("constantqdc")?)
    }
    /// Get the `constantq` output from the computation result.
    ///
    /// # Description
    ///
    /// the constant Q transform of the input frame
    pub fn constantq(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("constantq")?)
    }
}
