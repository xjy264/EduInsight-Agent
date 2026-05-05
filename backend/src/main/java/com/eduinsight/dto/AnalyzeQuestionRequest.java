package com.eduinsight.dto;

import jakarta.validation.constraints.NotBlank;
import lombok.Data;

@Data
public class AnalyzeQuestionRequest {
    @NotBlank(message = "题目文本不能为空")
    private String text;
}
