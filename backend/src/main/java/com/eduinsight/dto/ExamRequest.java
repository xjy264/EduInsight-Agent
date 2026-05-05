package com.eduinsight.dto;

import jakarta.validation.constraints.NotBlank;
import lombok.Data;

import java.time.LocalDate;

@Data
public class ExamRequest {
    @NotBlank(message = "考试名称不能为空")
    private String examName;
    @NotBlank(message = "科目不能为空")
    private String subject;
    @NotBlank(message = "年级不能为空")
    private String grade;
    @NotBlank(message = "班级不能为空")
    private String className;
    private LocalDate examDate;
    private String description;
}
