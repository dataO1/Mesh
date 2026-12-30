/// This algorithm emits a YAML or JSON representation of a Pool.
///
/// Each descriptor key in the Pool is decomposed into different nodes of the YAML
/// (JSON) format by splitting on the '.' character. For example a Pool that looks
/// like this:
///
///  foo.bar.some.thing: [23.1, 65.2, 21.3]
///
/// will be emitted as:
///
///  metadata:
///  essentia:
///  version: <version-number>
///
///  foo:
///  bar:
///  some:
///  thing: [23.1, 65.2, 21.3]
#[allow(dead_code)]
pub struct YamlOutput<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> YamlOutput<'a, crate::Initialized> {
    /// Sets the `doubleCheck` parameter.
    ///
    /// whether to double-check if the file has been correctly written to the disk
    pub fn double_check(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("doubleCheck", value)?;
        Ok(self)
    }
    /// Sets the `filename` parameter.
    ///
    /// output filename (use '-' to emit to stdout)
    pub fn filename(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("filename", value)?;
        Ok(self)
    }
    /// Sets the `writeVersion` parameter.
    ///
    /// whether to write the essentia version to the output file
    pub fn write_version(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("writeVersion", value)?;
        Ok(self)
    }
    /// Sets the `format` parameter.
    ///
    /// whether to output data in JSON or YAML format
    pub fn format(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("format", value)?;
        Ok(self)
    }
    /// Sets the `indent` parameter.
    ///
    /// (json only) how many characters to indent each line, or 0 for no newlines
    pub fn indent(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("indent", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        YamlOutput<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(YamlOutput {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> YamlOutput<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pool`: Pool to serialize into a YAML formatted file
    pub fn compute(
        &mut self,
        pool: impl crate::data::TryIntoDataContainer<crate::phantom::Pool>,
    ) -> Result<YamlOutputResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pool", pool)?;
        Ok(YamlOutputResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for YamlOutput<'a, crate::Initialized> {
    type Output = YamlOutput<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("YamlOutput")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct YamlOutputResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> YamlOutputResult<'algorithm, 'result> {}
